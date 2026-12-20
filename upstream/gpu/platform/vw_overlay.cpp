// SPDX-License-Identifier: GPL-2.0-or-later
#include "vw_overlay.h"

#include <algorithm>
#include <atomic>
#include <cfloat>
#include <chrono>
#include <initializer_list>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <mutex>
#include <vector>

#include <SDL3/SDL.h>
#include "vw_settings.h"
#include "vw_graphics.h"
#include "vw_perf_stats.h"
#include "../vwgpu.h"

extern "C" {
void runtime_restart(void); // src/probe.c: starts run.py again, ends this process
void runtime_restart_with(const char* name); // the same with another command (VW_CHOOSE_GAME_COMMAND)
// src/runtime_pad.c: button remapping (Controls tab).
int runtime_pad_button_count(void);
const char* runtime_pad_button_name(int i);
void runtime_pad_describe(int keyboard, int i, char* out, size_t size);
void runtime_pad_bind(int keyboard, int i, int source);
void runtime_pad_reset(int keyboard);
void runtime_pad_spec(int keyboard, char* out, size_t size);
// Keyboard icon bar (F2) and battle-map state (src/runtime_pad.c).
int runtime_pad_keyboard_hud_visible(void);
void runtime_pad_keyboard_hud_toggle(void);
int runtime_pad_map_active(void);
}
#include "imgui.h"
#include "imgui_internal.h" // RegisterUserTexture (save pictures)
#include "imgui_impl_vulkan.h"
#include "platform.h"

// DejaVu Sans (Cyrillic), embedded (third_party/fonts, Bitstream Vera license).
#ifdef _WIN32
asm(".section .rdata,\"dr\"\n"
    ".balign 16\n"
    ".global vw_font_ttf\n"
    "vw_font_ttf:\n"
    ".incbin \"" VW_FONT_PATH "\"\n"
    ".global vw_font_ttf_end\n"
    "vw_font_ttf_end:\n"
    ".text\n");
#else
asm(".section .rodata\n"
    ".balign 16\n"
    ".hidden vw_font_ttf\n"
    ".global vw_font_ttf\n"
    "vw_font_ttf:\n"
    ".incbin \"" VW_FONT_PATH "\"\n"
    ".hidden vw_font_ttf_end\n"
    ".global vw_font_ttf_end\n"
    "vw_font_ttf_end:\n"
    ".previous\n");
#endif
extern "C" const unsigned char vw_font_ttf[];
extern "C" const unsigned char vw_font_ttf_end[];

namespace VwOverlay {

namespace {

std::mutex imgui_mutex; // the ImGui context: window thread (input) and present thread
std::atomic<bool> initialized{false};
std::atomic<bool> menu_open{false};
bool r3_down = false, l2_down = false;
bool dirty = false; // settings changed while open: saved on close
int requested_tab = -1; // switch on the next frame (L1/R1, Q/E, menu opened)
// Keyboard legend (issue #50): the game's prompts follow the last active device (Xbox letters
// for keyboard/mouse), so F1 shows which key presses each one. The first key press of a session
// shows a hint for it for a few seconds.
std::atomic<bool> key_legend_open{false};
std::chrono::steady_clock::time_point key_hint_until{};
bool key_hint_shown = false;

// Controls tab: the PS4 button waiting for a new key (keyboard) or pad button, -1 none.
int binding_button = -1;
bool binding_keyboard = false;
// The game's text dialog (SetTextEntry), guarded by imgui_mutex.
std::atomic<bool> text_entry_active{false};
std::string text_entry_prompt, text_entry_text;
// The game's save list (sceSaveDataDialog): a choice made with the arrows/D-pad.
std::atomic<bool> choice_active{false};
std::string choice_title;
std::vector<std::string> choice_items;
int choice_index = 0;
std::atomic<int> choice_result{-1}; // -1 open, -2 cancelled, else the chosen index
// Save pictures: decoded by BeginChoice, made textures on the present thread (null = none).
// Closed lists' textures wait in choice_retired until the backend has destroyed them.
std::vector<VwPng::Image> choice_pictures;
std::vector<ImTextureData*> choice_textures, choice_retired;
std::atomic<bool> choice_retiring{false};
float base_scale = 1.0f;

// Present rate for the FPS counter.
std::chrono::steady_clock::time_point last_present{};
float last_frame_ms = 0.0f;
float frame_ms_avg = 0.0f;

void SetOpen(bool value) {
    if (menu_open.exchange(value) == value) {
        return;
    }
    ImGui::GetIO().MouseDrawCursor = value;
    if (value) {
        requested_tab = VwSettings::Get().menu_tab;
    }
    if (!value && dirty) {
        dirty = false;
        VwSettings::Save();
    }
}

ImGuiKey KeyFromSdl(SDL_Keycode key) {
    switch (key) {
    case SDLK_TAB: return ImGuiKey_Tab;
    case SDLK_LEFT: return ImGuiKey_LeftArrow;
    case SDLK_RIGHT: return ImGuiKey_RightArrow;
    case SDLK_UP: return ImGuiKey_UpArrow;
    case SDLK_DOWN: return ImGuiKey_DownArrow;
    case SDLK_PAGEUP: return ImGuiKey_PageUp;
    case SDLK_PAGEDOWN: return ImGuiKey_PageDown;
    case SDLK_HOME: return ImGuiKey_Home;
    case SDLK_END: return ImGuiKey_End;
    case SDLK_DELETE: return ImGuiKey_Delete;
    case SDLK_BACKSPACE: return ImGuiKey_Backspace;
    case SDLK_SPACE: return ImGuiKey_Space;
    case SDLK_RETURN: return ImGuiKey_Enter;
    case SDLK_KP_ENTER: return ImGuiKey_KeypadEnter;
    case SDLK_ESCAPE: return ImGuiKey_Escape;
    case SDLK_Q: return ImGuiKey_Q;
    case SDLK_E: return ImGuiKey_E;
    case SDLK_LCTRL: return ImGuiKey_LeftCtrl;
    case SDLK_RCTRL: return ImGuiKey_RightCtrl;
    case SDLK_LSHIFT: return ImGuiKey_LeftShift;
    case SDLK_RSHIFT: return ImGuiKey_RightShift;
    case SDLK_LALT: return ImGuiKey_LeftAlt;
    case SDLK_RALT: return ImGuiKey_RightAlt;
    default: return ImGuiKey_None;
    }
}

ImGuiKey KeyFromGamepad(u8 button) {
    switch (button) {
    case SDL_GAMEPAD_BUTTON_SOUTH: return ImGuiKey_GamepadFaceDown;
    case SDL_GAMEPAD_BUTTON_EAST: return ImGuiKey_GamepadFaceRight;
    case SDL_GAMEPAD_BUTTON_WEST: return ImGuiKey_GamepadFaceLeft;
    case SDL_GAMEPAD_BUTTON_NORTH: return ImGuiKey_GamepadFaceUp;
    case SDL_GAMEPAD_BUTTON_DPAD_UP: return ImGuiKey_GamepadDpadUp;
    case SDL_GAMEPAD_BUTTON_DPAD_DOWN: return ImGuiKey_GamepadDpadDown;
    case SDL_GAMEPAD_BUTTON_DPAD_LEFT: return ImGuiKey_GamepadDpadLeft;
    case SDL_GAMEPAD_BUTTON_DPAD_RIGHT: return ImGuiKey_GamepadDpadRight;
    case SDL_GAMEPAD_BUTTON_LEFT_SHOULDER: return ImGuiKey_GamepadL1;
    case SDL_GAMEPAD_BUTTON_RIGHT_SHOULDER: return ImGuiKey_GamepadR1;
    case SDL_GAMEPAD_BUTTON_START: return ImGuiKey_GamepadStart;
    case SDL_GAMEPAD_BUTTON_BACK: return ImGuiKey_GamepadBack;
    default: return ImGuiKey_None;
    }
}

float PixelDensity(SDL_WindowID id) {
    SDL_Window* window = SDL_GetWindowFromID(id);
    const float density = window ? SDL_GetWindowPixelDensity(window) : 1.0f;
    return density > 0.0f ? density : 1.0f;
}

// Marks the settings dirty when a widget changed them.
template <typename T>
void Store(std::atomic<T>& target, T value, bool changed) {
    if (changed) {
        target = value;
        dirty = true;
    }
}

void Checkbox(const char* label, std::atomic<bool>& value) {
    bool v = value;
    const bool changed = ImGui::Checkbox(label, &v);
    Store(value, v, changed);
}

// A combo over `count` labels storing an index or a value from `values`.
void Choice(const char* label, std::atomic<int>& target, const char* const* labels, const int* values,
            int count) {
    int current = 0;
    for (int i = 0; i < count; ++i) {
        if ((values ? values[i] : i) == target.load()) current = i;
    }
    if (ImGui::Combo(label, &current, labels, count)) {
        Store(target, values ? values[current] : current, true);
    }
}

// The note for the item under the mouse or the gamepad/keyboard focus, shown in the footer.
const char* footer_help = nullptr;

void Help(const char* text) {
    if (text && (ImGui::IsItemHovered(ImGuiHoveredFlags_AllowWhenDisabled) || ImGui::IsItemFocused())) {
        footer_help = text;
    }
}

// Two-column rows: the name on the left, the control on the right.
bool BeginRows(const char* id) {
    if (!ImGui::BeginTable(id, 2, ImGuiTableFlags_SizingStretchProp)) {
        return false;
    }
    ImGui::TableSetupColumn("name", ImGuiTableColumnFlags_WidthStretch, 0.52f);
    ImGui::TableSetupColumn("value", ImGuiTableColumnFlags_WidthStretch, 0.48f);
    return true;
}

void Row(const char* label) {
    ImGui::TableNextRow();
    ImGui::TableNextColumn();
    ImGui::AlignTextToFramePadding();
    ImGui::TextUnformatted(label);
    ImGui::TableNextColumn();
    ImGui::SetNextItemWidth(-FLT_MIN);
    ImGui::PushID(label);
}

void CheckRow(const char* label, std::atomic<bool>& value, const char* help = nullptr) {
    Row(label);
    Checkbox("##value", value);
    Help(help);
    ImGui::PopID();
}

void ChoiceRow(const char* label, std::atomic<int>& target, const char* const* labels, const int* values,
               int count, const char* help = nullptr) {
    Row(label);
    Choice("##value", target, labels, values, count);
    Help(help);
    ImGui::PopID();
}

void InfoRow(const char* label, const char* text) {
    Row(label);
    ImGui::TextDisabled("%s", text);
    ImGui::PopID();
}

void SliderRow(const char* label, std::atomic<int>& value, int lo, int hi, const char* format, const char* help) {
    Row(label);
    int v = value;
    if (ImGui::SliderInt("##value", &v, lo, hi, format, ImGuiSliderFlags_AlwaysClamp)) {
        Store(value, std::clamp(v, lo, hi), true);
    }
    Help(help);
    ImGui::PopID();
}

// The performance overlay's text with the current settings (also the menu's preview).
std::string OverlayText() {
    namespace P = VwPerfStats;
    const auto& s = VwSettings::Get();
    const unsigned items = s.overlay_items;
    if ((items & (P::Gpu | P::Cpu | P::Ram | P::Vram)) && initialized) {
        P::Start();
    }
    P::Sample sample = P::Latest();
    sample.fps = frame_ms_avg > 0.0f ? 1000.0f / frame_ms_avg : 0.0f;
    sample.frame_ms = frame_ms_avg;
    if (s.image_width > 0) {
        sample.resolution = std::to_string(s.image_width.load()) + "x" + std::to_string(s.image_height.load());
    }
    return P::Format(sample, items, s.overlay_layout == 0);
}

void ImageTab() {
    namespace G = VwGraphics;
    auto& s = VwSettings::Get();
    ImGui::SeparatorText("Display");
    if (BeginRows("##display")) {
        ChoiceRow("Display mode", s.display_mode, G::DisplayModeNames.data(), nullptr, G::DisplayModeCount,
                  "Windowed, borderless window or exclusive fullscreen.");
        ChoiceRow("Screen fit", s.screen_fit, G::ScreenFitNames.data(), nullptr, G::ScreenFitCount,
                  "How the game fits a screen of another shape (such as 16:10): Fit keeps aspect with bars, "
                  "Stretch fills the whole screen without cropping.");
        ImGui::BeginDisabled(s.display_mode != G::Windowed);
        ChoiceRow("Window size", s.window_size, G::WindowSizeNames.data(), nullptr, int(G::WindowSizes.size()),
                  "The window's size in Windowed mode. Fit screen is the largest that fits your screen; a "
                  "larger size is shrunk to fit. The window can also be resized by dragging its edge.");
        ImGui::EndDisabled();
        CheckRow("VSync", s.vsync, "Waits for the monitor: no tearing, a little more input delay.");
        ImGui::EndTable();
    }
    const int iw = s.image_width, ih = s.image_height, ww = s.window_width, wh = s.window_height;
    const bool upscaling = iw < ww && ih < wh;
    const bool downscaling = iw > ww || ih > wh;
    const bool rcas_blocked = s.rcas && !s.rcas_applied;
    ImGui::SeparatorText("Scaling and sharpening");
    if (BeginRows("##scaling")) {
        ChoiceRow("Anime4K", s.anime4k, G::Anime4kNames.data(), nullptr, G::Anime4kCount,
                  "Redraws the game's lines and art sharper. When the window is larger than the game's image "
                  "it also doubles the image, before FSR 1. Quality costs the most GPU time.");
        CheckRow("Upscale with FSR 1", s.fsr1,
                 "Enlarges a smaller game image to the window. For more FPS: Render resolution 720p + FSR 1.");
        ImGui::BeginDisabled(rcas_blocked);
        CheckRow("Sharpening (RCAS)", s.rcas,
                 rcas_blocked && downscaling ? "No effect: the game's image is larger than the window."
                 : rcas_blocked              ? "Needs FSR 1: the game's image is smaller than the window."
                                             : "Sharpens the final image.");
        ImGui::EndDisabled();
        ImGui::BeginDisabled(!s.rcas || rcas_blocked);
        SliderRow("Sharpening strength", s.rcas_strength, 0, 100, "%d%%", "How strong the sharpening is.");
        ImGui::EndDisabled();
        ImGui::EndTable();
    }
    ImGui::SeparatorText("Information");
    if (BeginRows("##image_info")) {
        char text[96];
        std::snprintf(text, sizeof(text), "%d x %d", iw, ih);
        InfoRow("Game image", text);
        std::snprintf(text, sizeof(text), "%d x %d", ww, wh);
        InfoRow("Window", text);
        InfoRow("Anime4K", !s.anime4k ? "off" : s.anime4k_upscaled ? "restore and x2 upscale" : "restore");
        InfoRow("FSR 1", !s.fsr1                ? "off"
                         : s.anime4k_upscaled   ? "no effect (Anime4K enlarged the image)"
                         : upscaling            ? "active"
                                                : "no effect (image not smaller than window)");
        InfoRow("Sharpening", s.rcas_applied ? (downscaling ? "applied (CAS)" : "applied") : "not applied");
        InfoRow("Supersampling", downscaling ? "on: the larger image is averaged down to the window" : "off");
        ImGui::EndTable();
    }
}

void PerformanceTab() {
    namespace G = VwGraphics;
    auto& s = VwSettings::Get();
    ImGui::SeparatorText("Frame rate");
    if (BeginRows("##frame_rate")) {
        ImGui::BeginDisabled(std::getenv("VW_FPS_LIMIT") && *std::getenv("VW_FPS_LIMIT"));
        ChoiceRow("FPS limit", s.fps_limit, G::FpsLimitNames.data(), G::FpsLimits.data(), int(G::FpsLimits.size()),
                  "Shows fewer frames per second: less GPU work, heat and battery use (handhelds, laptops). "
                  "The game keeps its normal speed. On a 60 Hz screen 30 is the smoothest; 40 suits a 120 Hz "
                  "or variable refresh screen (Steam Deck: set the screen to 40 Hz too).");
        ImGui::EndDisabled();
        ImGui::EndTable();
    }
    ImGui::SeparatorText("Applied on restart");
    if (BeginRows("##restart")) {
        static const char* const resolution_labels[] = {"Native (1080p)", "720p (less GPU work)",
                                                        "900p (less GPU work)", "1800p (supersampling)",
                                                        "4K (supersampling)", "1440p (experimental)"};
        ChoiceRow("Render resolution", s.render_resolution, resolution_labels, nullptr, int(G::Resolutions.size()),
                  "Above 1080p, supersampling: drawn larger and averaged down to the window (smoother "
                  "edges, sharper art, more GPU work). 720p and 900p: less GPU work for weak GPUs, softer image; the "
                  "layout stays the same.");
        static const char* const aspect_labels[] = {"16:9", "21:9 (ultrawide)", "32:9 (super ultrawide)", "16:10 (Steam Deck)"};
        ChoiceRow("Aspect ratio (experimental)", s.aspect_ratio, aspect_labels, nullptr, int(G::AspectRatios.size()),
                  "Wider than 16:9: more of the scene at the sides, for an ultrawide monitor. Menus and "
                  "text stay 16:9 in the middle. On a 16:9 screen it shows black bars above and below. "
                  "Experimental: not yet tested on an ultrawide monitor; reports are welcome (README, "
                  "Ultrawide).");
        // run.py: VW_RENDERERS lists the game executables this build has.
        if (const char* list = std::getenv("VW_RENDERERS"); list && std::strstr(list, "shadps4")) {
            static const char* const renderer_labels[] = {"Native (experimental)", "shadPS4"};
            ChoiceRow("Renderer", s.renderer, renderer_labels, nullptr, 2,
                      "Native: the port's own renderer (v1.6), faster, still experimental. shadPS4: the "
                      "emulated PS4 GPU of v1.5 and earlier, slower but long tested. When the game does not "
                      "start after a switch, the next start goes back to the previous renderer.");
        }
        ImGui::EndTable();
    }
}

// The remapping as vw.ini keeps it (key_map, pad_map); saved when the menu closes.
void StoreButtonMaps() {
    char spec[1024];
    runtime_pad_spec(1, spec, sizeof(spec));
    VwSettings::SetText("key_map", spec);
    runtime_pad_spec(0, spec, sizeof(spec));
    VwSettings::SetText("pad_map", spec);
    dirty = true;
}

// Called from HandleEvent (imgui_mutex held) while a button waits for its new key or pad button.
bool HandleBindingEvent(const SDL_Event& event) {
    if (event.type == SDL_EVENT_KEY_DOWN && !event.key.repeat) {
        const SDL_Scancode code = event.key.scancode;
        const char* name = SDL_GetScancodeName(code);
        // Esc cancels; Insert opens the menu; vw.ini can't hold names with , | or =.
        if (code != SDL_SCANCODE_ESCAPE && code != SDL_SCANCODE_INSERT && binding_keyboard && name && *name &&
            !std::strpbrk(name, ",|=")) {
            runtime_pad_bind(1, binding_button, int(code));
            StoreButtonMaps();
        }
        binding_button = -1;
        return true;
    }
    if (event.type == SDL_EVENT_GAMEPAD_BUTTON_DOWN) {
        if (!binding_keyboard) {
            runtime_pad_bind(0, binding_button, event.gbutton.button);
            StoreButtonMaps();
        }
        binding_button = -1; // on a key binding, any pad button cancels
        return true;
    }
    return event.type == SDL_EVENT_KEY_UP || event.type == SDL_EVENT_GAMEPAD_BUTTON_UP;
}

void ControlsTab() {
    static const char* const labels[] = {"Cross", "Circle", "Square", "Triangle", "L1", "R1", "L2", "R2", "L3",
                                         "R3", "Options", "Touchpad", "D-pad up", "D-pad down", "D-pad left",
                                         "D-pad right"};
    const int count = std::min(runtime_pad_button_count(), int(std::size(labels)));
    {
        // button_icons= (src/runtime_pad.c, src/unicorn_button_icons.h): the game's own PS4,
        // Xbox and Switch icons, switched at once.
        static const char* const keys[] = {"auto", "playstation", "xbox", "nintendo"};
        static const char* const names[] = {"Auto (the controller in use)", "PlayStation", "Xbox", "Nintendo"};
        const std::string current = VwSettings::Text("button_icons");
        int selected = 0;
        for (int i = 1; i < 4; ++i) {
            if (current == keys[i]) selected = i;
        }
        ImGui::AlignTextToFramePadding();
        ImGui::TextUnformatted("Button icons");
        ImGui::SameLine();
        ImGui::SetNextItemWidth(ImGui::GetFontSize() * 16.0f);
        if (ImGui::Combo("##button_icons", &selected, names, 4)) {
            VwSettings::SetText("button_icons", selected ? keys[selected] : "");
            dirty = true;
        }
    }
    {
        // stick_dead_zone= (src/runtime_pad.c): sticks that rest off centre drift without it.
        auto& s = VwSettings::Get();
        int zone = s.stick_dead_zone;
        ImGui::AlignTextToFramePadding();
        ImGui::TextUnformatted("Stick dead zone");
        ImGui::SameLine();
        ImGui::SetNextItemWidth(ImGui::GetFontSize() * 16.0f);
        if (ImGui::SliderInt("##stick_dead_zone", &zone, 0, VwSettings::StickDeadZoneMax, "%d%%",
                             ImGuiSliderFlags_AlwaysClamp)) {
            Store(s.stick_dead_zone, zone, true);
        }
        if (ImGui::IsItemHovered()) {
            ImGui::SetTooltip("How far a stick moves before the game sees it. Raise it if the cursor or "
                              "camera drifts by itself.");
        }
    }
    ImGui::TextWrapped("Choose a box, then press the new key or controller button (Esc cancels). Applied at "
                       "once. Sticks and triggers stay as they are; keyboard sticks: WASD and the arrow keys. "
                       "F2 toggles the in-game keyboard icon bar.");
    if (ImGui::BeginTable("##controls", 3, ImGuiTableFlags_SizingStretchProp | ImGuiTableFlags_RowBg)) {
        ImGui::TableSetupColumn("PS4 button", ImGuiTableColumnFlags_WidthStretch, 0.8f);
        ImGui::TableSetupColumn("Keyboard", ImGuiTableColumnFlags_WidthStretch, 1.0f);
        ImGui::TableSetupColumn("Controller", ImGuiTableColumnFlags_WidthStretch, 1.2f);
        ImGui::TableHeadersRow();
        for (int i = 0; i < count; ++i) {
            ImGui::TableNextRow();
            ImGui::TableNextColumn();
            ImGui::AlignTextToFramePadding();
            ImGui::TextUnformatted(labels[i]);
            for (int keyboard = 1; keyboard >= 0; --keyboard) {
                ImGui::TableNextColumn();
                char text[160];
                if (binding_button == i && binding_keyboard == bool(keyboard)) {
                    std::snprintf(text, sizeof(text), keyboard ? "press a key..." : "press a button...");
                } else {
                    runtime_pad_describe(keyboard, i, text, sizeof(text));
                    if (!text[0]) {
                        std::snprintf(text, sizeof(text), "(none)");
                    }
                }
                ImGui::PushID(i * 2 + keyboard);
                if (ImGui::Button(text, ImVec2(-FLT_MIN, 0))) {
                    binding_button = i;
                    binding_keyboard = keyboard;
                }
                if (ImGui::IsItemHovered() && ImGui::IsMouseClicked(ImGuiMouseButton_Right)) {
                    runtime_pad_bind(keyboard, i, -1); // right click: clear
                    StoreButtonMaps();
                }
                ImGui::PopID();
            }
        }
        ImGui::EndTable();
    }
    ImGui::TextDisabled("Right click a box to clear it.");
    if (ImGui::Button("Reset keyboard")) {
        runtime_pad_reset(1);
        StoreButtonMaps();
    }
    ImGui::SameLine();
    if (ImGui::Button("Reset controller")) {
        runtime_pad_reset(0);
        StoreButtonMaps();
    }
}

void OverlayTab() {
    namespace P = VwPerfStats;
    auto& s = VwSettings::Get();
    if (BeginRows("##overlay_on")) {
        CheckRow("Show overlay", s.show_fps, "The performance overlay in a corner of the screen.");
        ImGui::EndTable();
    }
    ImGui::BeginDisabled(!s.show_fps);
    ImGui::SeparatorText("What to show");
    if (ImGui::BeginTable("##overlay_items", 2, ImGuiTableFlags_SizingStretchProp)) {
        ImGui::TableNextColumn();
        static const char* const names[] = {"FPS", "Frametime", "Render resolution", "GPU (name and use)", "CPU (game)",
                                            "RAM (game / total)", "VRAM (used / available)"};
        for (unsigned item = 0; item < 7; ++item) {
            const unsigned bit = 1u << item;
            bool on = (s.overlay_items & bit) != 0;
            if (ImGui::Checkbox(names[item], &on)) {
                s.overlay_items = on ? (s.overlay_items | bit) : (s.overlay_items & ~bit);
                dirty = true;
            }
        }
        ImGui::TableNextColumn();
        ImGui::TextDisabled("Preview");
        ImGui::BeginChild("##preview", ImVec2(0, 0), ImGuiChildFlags_Borders | ImGuiChildFlags_AutoResizeY);
        ImGui::SetWindowFontScale(s.overlay_scale / 100.0f);
        const std::string text = OverlayText();
        ImGui::TextUnformatted(text.empty() ? "(nothing selected)" : text.c_str());
        ImGui::SetWindowFontScale(1.0f);
        ImGui::EndChild();
        ImGui::EndTable();
    }
    ImGui::SeparatorText("Appearance");
    if (BeginRows("##appearance")) {
        SliderRow("Font size", s.overlay_scale, 50, 300, "%d%%", "Size of the overlay text.");
        static const char* const corners[] = {"Top left", "Top right", "Bottom left", "Bottom right"};
        ChoiceRow("Corner", s.overlay_corner, corners, nullptr, 4, "Where the overlay sits.");
        SliderRow("Background opacity", s.overlay_opacity, 0, 100, "%d%%", "0% is no background.");
        static const char* const layouts[] = {"One line", "One item per line"};
        ChoiceRow("Layout", s.overlay_layout, layouts, nullptr, 2, "Items side by side or stacked.");
        ImGui::EndTable();
    }
    ImGui::EndDisabled();
    ImGui::SeparatorText("About");
    if (BeginRows("##about")) {
        char text[160];
        InfoRow("Game", Platform::game_serial.c_str());
        InfoRow("Renderer", "Native (experimental)");
        static const char* const language_labels[] = {
            "Game default", "Japanese", "Traditional Chinese", "Simplified Chinese", "Korean (needs Unicorn_KO.CPK)",
            "English (Switch text or English patch)", "Fran\xc3\xa7" "ais (Switch text)", "Espa\xc3\xb1" "ol (Switch text)",
            "Deutsch (Switch text)", "Italiano (Switch text)"};
        static_assert(std::size(language_labels) == VwGraphics::TextLanguages.size());
        ChoiceRow("Text language (on restart)", s.text_language, language_labels, nullptr,
                  int(std::size(language_labels)),
                  "Game default: Traditional Chinese on the Asia version; with the English patch, its text "
                  "in the game's English mode (Traditional Chinese shows it the old way). The Switch text "
                  "languages need that language's Unicorn_XX.CPK from your Switch dump in data/languages "
                  "(docs/LANGUAGE_MODS.md).");
        CheckRow("Unlock True Zenoiran difficulty", s.unlock_true_zenoiran,
                 "Offer True Zenoiran in the New Game difficulty prompt (after Palevia Harbor) "
                 "without needing a cleared save (#110). Takes effect next time the prompt opens.");
        VwSettings::SyncTrueZenoiran();
        static const char* const preview_labels[] = {
            "Exact (default)", "Imperfect (5-run average)", "Hidden (blind)"};
        ChoiceRow("Battle preview", s.battle_preview, preview_labels, nullptr,
                  int(std::size(preview_labels)),
                  "Exact: vanilla deterministic forecast. Imperfect: average of 5 RNG seeds. "
                  "Hidden: suppress predicted HP/damage (ports of melisand.re, #128). Applies live.");
        VwSettings::SyncBattlePreview();
        CheckRow("Freeze battle timer", s.battle_timer_freeze,
                 "Pause the in-stage battle countdown clock (port of melisand.re, #128). Applies live.");
        VwSettings::SyncBattleTimer();
        CheckRow("Check for updates at start", s.check_updates,
                 "The start program looks for a newer version of the port and asks before downloading.");
        ImGui::EndTable();
    }
    // The start program (launcher/vw_launcher.py) asks for the folder again, then starts the game.
    ImGui::BeginDisabled(!std::getenv("VW_CHOOSE_GAME_COMMAND"));
    if (ImGui::Button("Change game folder (restarts the game)")) {
        VwSettings::Save();
        runtime_restart_with("VW_CHOOSE_GAME_COMMAND");
    }
    ImGui::EndDisabled();
}

// Startup options changed since this launch (applied by "Apply and restart").
int RestartChanges() {
    const auto& s = VwSettings::Get();
    return (s.render_resolution != s.startup_render_resolution) + (s.aspect_ratio != s.startup_aspect_ratio) +
           (s.text_language != s.startup_text_language) + (s.renderer != s.startup_renderer);
}

void Menu() {
    auto& s = VwSettings::Get();
    const ImGuiViewport* viewport = ImGui::GetMainViewport();
    ImGui::SetNextWindowPos(ImVec2(viewport->WorkPos.x + viewport->WorkSize.x * 0.5f,
                                   viewport->WorkPos.y + viewport->WorkSize.y * 0.5f),
                            ImGuiCond_Appearing, ImVec2(0.5f, 0.5f));
    ImGui::SetNextWindowSize(ImVec2(std::min(760.0f * base_scale, viewport->WorkSize.x * 0.95f),
                                    std::min(680.0f * base_scale, viewport->WorkSize.y * 0.9f)),
                             ImGuiCond_Appearing);
    bool keep_open = true;
    // vw: the game's own title (param.sfo), not a fixed one. The menu font has Latin letters
    // only: the Asia version's Chinese title showed as boxes.
    static const std::string heading = [] {
        const std::string_view title = Platform::game_title;
        const bool latin = std::all_of(title.begin(), title.end(), [](char c) { return (unsigned char)c < 0x80; });
        return std::string(title.empty() || !latin ? "PC settings" : title) + "  (Insert / R3+L2)";
    }();
    if (!ImGui::Begin(heading.c_str(), &keep_open, ImGuiWindowFlags_NoCollapse)) {
        ImGui::End();
        return;
    }
    footer_help = nullptr;
    constexpr int TabCount = 4;
    const ImGuiIO& io = ImGui::GetIO();
    if (!io.WantTextInput) {
        const int step = ImGui::IsKeyPressed(ImGuiKey_GamepadR1, false) || ImGui::IsKeyPressed(ImGuiKey_E, false) ? 1
                         : ImGui::IsKeyPressed(ImGuiKey_GamepadL1, false) || ImGui::IsKeyPressed(ImGuiKey_Q, false)
                             ? -1
                             : 0;
        if (step) {
            requested_tab = (s.menu_tab + step + TabCount) % TabCount;
        }
    }
    const float footer = ImGui::GetFrameHeightWithSpacing() * 2.0f + ImGui::GetTextLineHeightWithSpacing() * 2.0f;
    if (ImGui::BeginTabBar("##tabs")) {
        static const char* const tabs[TabCount] = {"Image", "Performance", "Controls", "Overlay"};
        for (int tab = 0; tab < TabCount; ++tab) {
            const ImGuiTabItemFlags flags = requested_tab == tab ? ImGuiTabItemFlags_SetSelected : 0;
            if (!ImGui::BeginTabItem(tabs[tab], nullptr, flags)) {
                continue;
            }
            if (s.menu_tab != tab && requested_tab < 0) {
                s.menu_tab = tab;
                dirty = true;
            }
            if (ImGui::BeginChild("##body", ImVec2(0, -footer))) {
                switch (tab) {
                case 0: ImageTab(); break;
                case 1: PerformanceTab(); break;
                case 2: ControlsTab(); break;
                default: OverlayTab(); break;
                }
            }
            ImGui::EndChild();
            ImGui::EndTabItem();
        }
        if (requested_tab >= 0) {
            s.menu_tab = requested_tab;
            dirty = true;
            requested_tab = -1;
        }
        ImGui::EndTabBar();
    }

    ImGui::Separator();
    ImGui::PushTextWrapPos(0.0f);
    ImGui::TextDisabled("%s", footer_help ? footer_help : "L1 / R1 or Q / E: switch tabs. Settings are saved in vw.ini.");
    ImGui::PopTextWrapPos();
    if (const int changes = RestartChanges()) {
        ImGui::TextColored(ImVec4(0.85f, 0.72f, 0.45f, 1.0f), "%d change%s need%s a restart (unsaved progress is lost).",
                           changes, changes == 1 ? "" : "s", changes == 1 ? "s" : "");
        ImGui::SameLine();
        ImGui::BeginDisabled(!std::getenv("VW_RESTART_COMMAND"));
        if (ImGui::Button("Apply and restart")) {
            // The new launch confirms the options once the game shows; run.py restores the
            // previous ones if it never does (restart_unconfirmed).
            s.restart_unconfirmed = true;
            VwSettings::Save();
            runtime_restart();
        }
        ImGui::EndDisabled();
    } else {
        ImGui::NewLine();
    }
    // Quit (issue #91): the same way out as closing the window, after a confirmation.
    if (ImGui::Button("Quit game")) {
        ImGui::OpenPopup("Quit the game?");
    }
    if (ImGui::BeginPopupModal("Quit the game?", nullptr, ImGuiWindowFlags_AlwaysAutoResize)) {
        ImGui::TextUnformatted("Progress since your last save is lost.");
        if (ImGui::Button("Quit")) {
            vwgpu_quit();
            ImGui::CloseCurrentPopup();
        }
        ImGui::SameLine();
        if (ImGui::Button("Cancel")) {
            ImGui::CloseCurrentPopup();
        }
        ImGui::EndPopup();
    }
    ImGui::SameLine();
    const float close_width = ImGui::CalcTextSize("Close").x + ImGui::GetStyle().FramePadding.x * 2;
    ImGui::SetCursorPosX(ImGui::GetCursorPosX() + ImGui::GetContentRegionAvail().x - close_width);
    if (ImGui::Button("Close")) {
        keep_open = false;
    }
    ImGui::End();
    if (!keep_open) {
        SetOpen(false);
    }
}

// The game's text dialog: what is typed, and how to finish (keyboard or controller).
void TextEntryBox() {
    const ImGuiViewport* viewport = ImGui::GetMainViewport();
    ImGui::SetNextWindowPos(ImVec2(viewport->WorkPos.x + viewport->WorkSize.x * 0.5f,
                                   viewport->WorkPos.y + viewport->WorkSize.y * 0.42f),
                            ImGuiCond_Always, ImVec2(0.5f, 0.5f));
    ImGui::SetNextWindowSizeConstraints(ImVec2(viewport->WorkSize.x * 0.32f, 0.0f),
                                        ImVec2(viewport->WorkSize.x * 0.8f, FLT_MAX));
    ImGui::SetNextWindowBgAlpha(0.92f);
    ImGui::Begin("##text_entry", nullptr,
                 ImGuiWindowFlags_NoDecoration | ImGuiWindowFlags_AlwaysAutoResize |
                     ImGuiWindowFlags_NoInputs | ImGuiWindowFlags_NoNav |
                     ImGuiWindowFlags_NoFocusOnAppearing);
    ImGui::TextColored(ImVec4(0.85f, 0.72f, 0.45f, 1.0f), "%s", text_entry_prompt.c_str());
    ImGui::Separator();
    ImGui::SetWindowFontScale(1.4f);
    ImGui::Text("%s_", text_entry_text.c_str());
    ImGui::SetWindowFontScale(1.0f);
    ImGui::Separator();
    ImGui::TextDisabled("Keyboard: type, Backspace to erase, Enter = OK, Esc = cancel");
    ImGui::TextDisabled("Controller: Cross (A) = OK, Circle (B) = cancel");
    ImGui::End();
}

void ChoiceBox() {
    const ImGuiViewport* viewport = ImGui::GetMainViewport();
    ImGui::SetNextWindowPos(ImVec2(viewport->WorkPos.x + viewport->WorkSize.x * 0.5f,
                                   viewport->WorkPos.y + viewport->WorkSize.y * 0.5f),
                            ImGuiCond_Always, ImVec2(0.5f, 0.5f));
    ImGui::SetNextWindowSizeConstraints(ImVec2(viewport->WorkSize.x * 0.36f, 0.0f),
                                        ImVec2(viewport->WorkSize.x * 0.8f, viewport->WorkSize.y * 0.8f));
    ImGui::SetNextWindowBgAlpha(0.94f);
    ImGui::Begin("##choice", nullptr,
                 ImGuiWindowFlags_NoDecoration | ImGuiWindowFlags_AlwaysAutoResize |
                     ImGuiWindowFlags_NoInputs | ImGuiWindowFlags_NoNav |
                     ImGuiWindowFlags_NoFocusOnAppearing);
    ImGui::TextColored(ImVec4(0.85f, 0.72f, 0.45f, 1.0f), "%s", choice_title.c_str());
    ImGui::Separator();
    // Save pictures are 228x128; rows without one keep the text aligned when others have one.
    const bool pictures = std::any_of(choice_textures.begin(), choice_textures.end(),
                                      [](ImTextureData* tex) { return tex != nullptr; });
    const ImVec2 picture_size(228.0f * base_scale, 128.0f * base_scale);
    for (int i = 0; i < int(choice_items.size()); ++i) {
        const bool selected = i == choice_index;
        ImGui::BeginGroup();
        ImTextureData* tex = i < int(choice_textures.size()) ? choice_textures[i] : nullptr;
        if (tex) {
            ImGui::Image(tex->GetTexRef(), picture_size);
        } else if (pictures) {
            ImGui::Dummy(picture_size);
        }
        if (pictures) {
            ImGui::SameLine();
        }
        if (selected) {
            ImGui::TextColored(ImVec4(1.0f, 0.9f, 0.55f, 1.0f), "> %s", choice_items[i].c_str());
        } else {
            ImGui::Text("  %s", choice_items[i].c_str());
        }
        ImGui::EndGroup();
        if (selected) {
            if (pictures) {
                const ImVec2 min = ImGui::GetItemRectMin(), max = ImGui::GetItemRectMax();
                const float pad = 3.0f * base_scale;
                ImGui::GetWindowDrawList()->AddRect(ImVec2(min.x - pad, min.y - pad),
                                                    ImVec2(max.x + pad, max.y + pad),
                                                    IM_COL32(255, 230, 140, 255), 0.0f, 0,
                                                    2.0f * base_scale);
            }
            ImGui::SetScrollHereY();
        }
    }
    ImGui::Separator();
    ImGui::TextDisabled("Up/Down or D-pad: choose   Enter or Cross (A): OK   Esc or Circle (B): cancel");
    ImGui::End();
}

void FpsCounter() {
    const auto& s = VwSettings::Get();
    const std::string text = OverlayText();
    if (text.empty()) {
        return;
    }
    const ImGuiViewport* viewport = ImGui::GetMainViewport();
    const float pad = 12.0f * base_scale;
    const int corner = s.overlay_corner;
    const bool right = corner == 1 || corner == 3, bottom = corner >= 2;
    ImGui::SetNextWindowPos(ImVec2(right ? viewport->WorkPos.x + viewport->WorkSize.x - pad : viewport->WorkPos.x + pad,
                                   bottom ? viewport->WorkPos.y + viewport->WorkSize.y - pad : viewport->WorkPos.y + pad),
                            ImGuiCond_Always, ImVec2(right ? 1.0f : 0.0f, bottom ? 1.0f : 0.0f));
    ImGui::SetNextWindowBgAlpha(s.overlay_opacity / 100.0f);
    ImGui::Begin("##fps", nullptr,
                 ImGuiWindowFlags_NoDecoration | ImGuiWindowFlags_AlwaysAutoResize |
                     ImGuiWindowFlags_NoInputs | ImGuiWindowFlags_NoNav |
                     ImGuiWindowFlags_NoFocusOnAppearing);
    ImGui::SetWindowFontScale(s.overlay_scale / 100.0f);
    ImGui::TextUnformatted(text.c_str());
    ImGui::End();
}

bool KeyHintShowing() {
    return key_hint_until != std::chrono::steady_clock::time_point{} &&
           std::chrono::steady_clock::now() < key_hint_until;
}

// ---- Keyboard keycap icons (the game has no keyboard sprite set; drawn in the overlay) ----
enum class KeyIcon { None, Mouse, MouseLeft, MouseRight, ArrowLeft, ArrowRight, ArrowUp, ArrowDown };
struct KeycapSpec {
    KeyIcon icon = KeyIcon::None;
    char text[24] = {};
};

KeycapSpec MakeKeycap(const char* raw) {
    KeycapSpec k;
    while (*raw == ' ') ++raw;
    size_t len = std::strlen(raw);
    while (len && raw[len - 1] == ' ') --len;
    char name[48];
    if (len >= sizeof(name)) len = sizeof(name) - 1;
    std::memcpy(name, raw, len);
    name[len] = 0;
    if (name[0] == '@') {
        if (!std::strcmp(name, "@MOUSE")) k.icon = KeyIcon::Mouse;
        else if (!std::strcmp(name, "@LMB")) k.icon = KeyIcon::MouseLeft;
        else if (!std::strcmp(name, "@RMB")) k.icon = KeyIcon::MouseRight;
        else if (!std::strcmp(name, "@LEFT")) k.icon = KeyIcon::ArrowLeft;
        else if (!std::strcmp(name, "@RIGHT")) k.icon = KeyIcon::ArrowRight;
        else if (!std::strcmp(name, "@UP")) k.icon = KeyIcon::ArrowUp;
        else if (!std::strcmp(name, "@DOWN")) k.icon = KeyIcon::ArrowDown;
        if (k.icon != KeyIcon::None) return k;
    }
    struct Alias { const char* from; const char* to; };
    static const Alias aliases[] = {
        {"Left", "@LEFT"}, {"Right", "@RIGHT"}, {"Up", "@UP"}, {"Down", "@DOWN"},
        {"Arrow Left", "@LEFT"}, {"Arrow Right", "@RIGHT"}, {"Arrow Up", "@UP"}, {"Arrow Down", "@DOWN"},
        {"Space", "SPACE"}, {"Spacebar", "SPACE"}, {"Return", "ENTER"}, {"Enter", "ENTER"},
        {"KP Enter", "ENTER"}, {"Left Shift", "SHIFT"}, {"Right Shift", "R SHIFT"},
        {"Left Ctrl", "CTRL"}, {"Right Ctrl", "R CTRL"}, {"Left Alt", "ALT"}, {"Right Alt", "R ALT"},
        {"Escape", "ESC"}, {"Backspace", "BKSP"}, {"Tab", "TAB"}, {"Delete", "DEL"},
        {"Insert", "INS"}, {"Page Up", "PGUP"}, {"Page Down", "PGDN"}, {"Home", "HOME"}, {"End", "END"},
    };
    for (const Alias& a : aliases) {
        if (SDL_strcasecmp(name, a.from)) continue;
        if (a.to[0] == '@') {
            if (!std::strcmp(a.to, "@LEFT")) k.icon = KeyIcon::ArrowLeft;
            else if (!std::strcmp(a.to, "@RIGHT")) k.icon = KeyIcon::ArrowRight;
            else if (!std::strcmp(a.to, "@UP")) k.icon = KeyIcon::ArrowUp;
            else k.icon = KeyIcon::ArrowDown;
            return k;
        }
        std::snprintf(k.text, sizeof(k.text), "%s", a.to);
        return k;
    }
    size_t j = 0;
    for (; name[j] && j + 1 < sizeof(k.text) && j < 12; ++j) {
        const char c = name[j];
        k.text[j] = (c >= 'a' && c <= 'z') ? char(c - 'a' + 'A') : c;
    }
    k.text[j] = 0;
    if (!k.text[0]) std::snprintf(k.text, sizeof(k.text), "?");
    return k;
}

float KeycapFontSize(const KeycapSpec& k, float h) {
    const size_t n = std::strlen(k.text);
    if (n <= 1) return h * 0.50f;
    if (n <= 3) return h * 0.40f;
    if (n <= 5) return h * 0.34f;
    return h * 0.28f;
}

ImVec2 KeycapSize(const KeycapSpec& k, float h) {
    if (k.icon != KeyIcon::None) return ImVec2(h * 1.15f, h);
    if (std::strlen(k.text) <= 1) return ImVec2(h, h);
    const float fs = KeycapFontSize(k, h);
    const ImVec2 ts = ImGui::GetFont()->CalcTextSizeA(fs, FLT_MAX, 0.0f, k.text);
    return ImVec2(std::max(h, ts.x + h * 0.72f), h);
}

// A glass-and-gold keycap: dark face, bronze side, gold rim, soft top gloss and a centred glyph.
void DrawKeycap(ImDrawList* dl, ImVec2 pos, float h, const KeycapSpec& k) {
    const ImVec2 sz = KeycapSize(k, h);
    const float x = pos.x, y = pos.y, w = sz.x;
    const float round = h * 0.21f;
    const ImVec2 faceMin(x, y), faceMax(x + w, y + h * 0.86f);
    const float faceCy = y + h * 0.43f;
    const ImU32 shadow = IM_COL32(0, 0, 0, 125);
    const ImU32 side = IM_COL32(96, 73, 38, 245);
    const ImU32 body = IM_COL32(17, 22, 37, 250);
    const ImU32 rim = IM_COL32(216, 174, 99, 242);
    const ImU32 ink = IM_COL32(255, 240, 205, 255);
    dl->AddRectFilled(ImVec2(x + w * 0.06f, y + h * 0.18f), ImVec2(x + w * 0.94f, y + h), shadow, round);
    dl->AddRectFilled(ImVec2(x + w * 0.035f, y + h * 0.11f), ImVec2(x + w * 0.965f, y + h * 0.97f), side, round);
    dl->AddRectFilled(faceMin, faceMax, body, round);
    dl->AddRectFilled(ImVec2(x + w * 0.12f, y + h * 0.08f), ImVec2(x + w * 0.88f, y + h * 0.42f),
                      IM_COL32(255, 228, 162, 26), round * 0.55f);
    dl->AddRect(faceMin, faceMax, rim, round, 0, std::max(1.0f, h * 0.052f));
    dl->AddRect(ImVec2(x + w * 0.06f, y + h * 0.055f), ImVec2(x + w * 0.94f, y + h * 0.805f),
                IM_COL32(255, 236, 182, 28), round * 0.72f, 0, 1.0f);
    const float cx = x + w * 0.5f;
    switch (k.icon) {
    case KeyIcon::ArrowLeft:
        dl->AddTriangleFilled(ImVec2(cx - h * 0.19f, faceCy), ImVec2(cx + h * 0.16f, faceCy - h * 0.19f),
                              ImVec2(cx + h * 0.16f, faceCy + h * 0.19f), ink);
        break;
    case KeyIcon::ArrowRight:
        dl->AddTriangleFilled(ImVec2(cx + h * 0.19f, faceCy), ImVec2(cx - h * 0.16f, faceCy - h * 0.19f),
                              ImVec2(cx - h * 0.16f, faceCy + h * 0.19f), ink);
        break;
    case KeyIcon::ArrowUp:
        dl->AddTriangleFilled(ImVec2(cx, faceCy - h * 0.19f), ImVec2(cx - h * 0.19f, faceCy + h * 0.15f),
                              ImVec2(cx + h * 0.19f, faceCy + h * 0.15f), ink);
        break;
    case KeyIcon::ArrowDown:
        dl->AddTriangleFilled(ImVec2(cx, faceCy + h * 0.19f), ImVec2(cx - h * 0.19f, faceCy - h * 0.15f),
                              ImVec2(cx + h * 0.19f, faceCy - h * 0.15f), ink);
        break;
    case KeyIcon::Mouse:
    case KeyIcon::MouseLeft:
    case KeyIcon::MouseRight: {
        const float mw = h * 0.58f, mh = h * 0.68f;
        const float x0 = cx - mw * 0.5f, y0 = faceCy - mh * 0.5f, x1 = cx + mw * 0.5f, y1 = faceCy + mh * 0.5f;
        const float mr = mw * 0.46f;
        const float inset = h * 0.065f, split = h * 0.035f;
        dl->AddRectFilled(ImVec2(x0, y0), ImVec2(x1, y1), IM_COL32(10, 14, 25, 255), mr);
        const ImU32 active = IM_COL32(244, 194, 94, 255);
        if (k.icon != KeyIcon::MouseRight)
            dl->AddRectFilled(ImVec2(x0 + inset, y0 + inset), ImVec2(cx - split, faceCy - split * 0.4f), active, mr * 0.45f);
        if (k.icon != KeyIcon::MouseLeft)
            dl->AddRectFilled(ImVec2(cx + split, y0 + inset), ImVec2(x1 - inset, faceCy - split * 0.4f), active, mr * 0.45f);
        const float thick = std::max(1.1f, h * 0.055f);
        dl->AddRect(ImVec2(x0, y0), ImVec2(x1, y1), rim, mr, 0, thick);
        dl->AddLine(ImVec2(cx, y0), ImVec2(cx, faceCy), rim, thick);
        dl->AddLine(ImVec2(x0, faceCy), ImVec2(x1, faceCy), rim, thick);
        break;
    }
    case KeyIcon::None:
    default: {
        const float fs = KeycapFontSize(k, h);
        const ImVec2 ts = ImGui::GetFont()->CalcTextSizeA(fs, FLT_MAX, 0.0f, k.text);
        const ImVec2 at(x + (w - ts.x) * 0.5f, faceCy - ts.y * 0.5f);
        dl->AddText(ImGui::GetFont(), fs, ImVec2(at.x + 0.6f, at.y + 0.9f), IM_COL32(0, 0, 0, 150), k.text);
        dl->AddText(ImGui::GetFont(), fs, at, ink, k.text);
        break;
    }
    }
}

void KeycapWidget(const KeycapSpec& k, float h) {
    const ImVec2 pos = ImGui::GetCursorScreenPos();
    ImGui::Dummy(KeycapSize(k, h));
    DrawKeycap(ImGui::GetWindowDrawList(), pos, h, k);
}

void KeycapName(const char* name, float h) { KeycapWidget(MakeKeycap(name), h); }

// "Space, Enter" -> [SPACE] [ENTER], at most max_keys icons (+ when there are more bindings).
void DrawBindingKeycaps(const char* binding, float h, int max_keys) {
    if (!binding || !*binding) {
        ImGui::TextUnformatted("(none)");
        return;
    }
    int count = 0;
    bool more = false;
    for (const char* p = binding; *p;) {
        const char* comma = std::strstr(p, ", ");
        size_t n = comma ? size_t(comma - p) : std::strlen(p);
        char name[48];
        if (n >= sizeof(name)) n = sizeof(name) - 1;
        std::memcpy(name, p, n);
        name[n] = 0;
        p = comma ? comma + 2 : p + std::strlen(p);
        if (!name[0]) continue;
        if (count >= max_keys) {
            more = true;
            break;
        }
        if (count) ImGui::SameLine(0, h * 0.16f);
        KeycapName(name, h);
        ++count;
    }
    if (more) {
        ImGui::SameLine(0, h * 0.10f);
        ImGui::TextDisabled("+");
    }
    if (!count) ImGui::TextUnformatted("(none)");
}

// Menu action names for runtime_pad's button order (cross, circle, square, triangle, ...).
constexpr const char* kLegendActions[16] = {
    "Cross - confirm", "Circle - back", "Square", "Triangle", "L1", "R1", "L2", "R2",
    "L3 (press)", "R3 (press)", "Options", "Touchpad", "D-pad up", "D-pad down", "D-pad left", "D-pad right"};

void KeyLegend() {
    const ImGuiViewport* viewport = ImGui::GetMainViewport();
    const float pad = 12.0f * base_scale;
    ImGui::SetNextWindowPos(ImVec2(viewport->WorkPos.x + viewport->WorkSize.x - pad, viewport->WorkPos.y + pad),
                            ImGuiCond_Always, ImVec2(1.0f, 0.0f));
    ImGui::SetNextWindowBgAlpha(0.88f);
    ImGui::Begin("##key_legend", nullptr,
                 ImGuiWindowFlags_NoDecoration | ImGuiWindowFlags_AlwaysAutoResize |
                     ImGuiWindowFlags_NoInputs | ImGuiWindowFlags_NoNav |
                     ImGuiWindowFlags_NoFocusOnAppearing);
    ImGui::TextColored(ImVec4(0.85f, 0.72f, 0.45f, 1.0f), "Keyboard keys (F1 closes, F2 toggles the icon bar)");
    ImGui::Separator();
    const float kh = ImGui::GetFontSize() * 1.38f;
    if (ImGui::BeginTable("##keys", 2, ImGuiTableFlags_SizingFixedFit)) {
        static_assert(std::size(kLegendActions) == 16);
        const int count = std::min(runtime_pad_button_count(), int(std::size(kLegendActions)));
        for (int i = 0; i < count; ++i) {
            char keys[160];
            runtime_pad_describe(1, i, keys, sizeof(keys));
            ImGui::TableNextRow();
            ImGui::TableNextColumn();
            ImGui::AlignTextToFramePadding();
            ImGui::TextUnformatted(kLegendActions[i]);
            ImGui::TableNextColumn();
            // The touchpad also has Tab (its left half) and Backspace (its right half), fixed keys
            // outside the bindings (runtime_pad.c).
            const bool touchpad = i == 11;
            if (touchpad) {
                char all[256];
                std::snprintf(all, sizeof(all), "%s%sTab, Backspace", keys, *keys ? ", " : "");
                DrawBindingKeycaps(all, kh, 4);
                ImGui::SameLine(0, kh * 0.22f);
                ImGui::TextDisabled("(Backspace = right)");
            } else {
                DrawBindingKeycaps(keys, kh, 3);
            }
        }
        ImGui::TableNextRow();
        ImGui::TableNextColumn();
        ImGui::AlignTextToFramePadding();
        ImGui::TextUnformatted("Left stick");
        ImGui::TableNextColumn();
        KeycapName("W", kh);
        ImGui::SameLine(0, kh * 0.16f); KeycapName("A", kh);
        ImGui::SameLine(0, kh * 0.16f); KeycapName("S", kh);
        ImGui::SameLine(0, kh * 0.16f); KeycapName("D", kh);
        ImGui::TableNextRow();
        ImGui::TableNextColumn();
        ImGui::AlignTextToFramePadding();
        ImGui::TextUnformatted("Right stick");
        ImGui::TableNextColumn();
        ImGui::AlignTextToFramePadding();
        ImGui::TextUnformatted("Arrow keys (menus: D-pad)");
        ImGui::EndTable();
    }
    ImGui::Separator();
    ImGui::TextUnformatted("Mouse: move to navigate (virtual left stick), left click confirm, right click back, wheel scroll.");
    ImGui::TextDisabled("Battle map: mouse moves the glove cursor (captured, no screen-edge stop), arrow keys the camera.");
    ImGui::TextDisabled("Change keys: Insert > Controls. Keyboard icon bar: F2.");
    ImGui::End();
}

void KeyHint() {
    const ImGuiViewport* viewport = ImGui::GetMainViewport();
    const float pad = 12.0f * base_scale;
    ImGui::SetNextWindowPos(ImVec2(viewport->WorkPos.x + viewport->WorkSize.x - pad, viewport->WorkPos.y + pad),
                            ImGuiCond_Always, ImVec2(1.0f, 0.0f));
    ImGui::SetNextWindowBgAlpha(0.7f);
    ImGui::Begin("##key_hint", nullptr,
                 ImGuiWindowFlags_NoDecoration | ImGuiWindowFlags_AlwaysAutoResize |
                     ImGuiWindowFlags_NoInputs | ImGuiWindowFlags_NoNav |
                     ImGuiWindowFlags_NoFocusOnAppearing);
    ImGui::TextUnformatted("Keyboard icon bar is off (F2 shows it). F1 lists every key.\n"
                           "Mouse: move to navigate menus, left click confirm, right click back, wheel scroll.\n"
                           "The battle map uses the game's glove cursor.");
    ImGui::End();
}

// ---- In-game keyboard icon bar: keycap prompts for the active keyboard/mouse setup ----
struct HudChip {
    KeycapSpec keys[4];
    int key_count = 0;
    const char* label = "";
};

const char* FirstBinding(int button, char* out, size_t size) {
    out[0] = 0;
    char all[192];
    runtime_pad_describe(1, button, all, sizeof(all));
    if (!all[0]) return out;
    const char* comma = std::strstr(all, ", ");
    size_t n = comma ? size_t(comma - all) : std::strlen(all);
    if (n >= size) n = size - 1;
    std::memcpy(out, all, n);
    out[n] = 0;
    return out;
}

float HudChipKeysWidth(const HudChip& c, float h) {
    float w = 0.0f;
    for (int i = 0; i < c.key_count; ++i) {
        if (i) w += h * 0.16f;
        w += KeycapSize(c.keys[i], h).x;
    }
    return w;
}

float HudChipWidth(const HudChip& c, float h) {
    return HudChipKeysWidth(c, h) + h * 0.38f + ImGui::CalcTextSize(c.label).x;
}

void DrawHudChip(ImDrawList* dl, ImVec2 pos, float h, const HudChip& c) {
    float x = pos.x;
    for (int i = 0; i < c.key_count; ++i) {
        if (i) x += h * 0.16f;
        DrawKeycap(dl, ImVec2(x, pos.y), h, c.keys[i]);
        x += KeycapSize(c.keys[i], h).x;
    }
    x += h * 0.38f;
    const float ty = pos.y + h * 0.43f - ImGui::GetTextLineHeight() * 0.5f;
    dl->AddText(ImVec2(x, ty + 0.8f), IM_COL32(0, 0, 0, 150), c.label);
    dl->AddText(ImVec2(x, ty), IM_COL32(240, 231, 211, 255), c.label);
}

bool KeyboardHudShowing() {
    return runtime_pad_keyboard_hud_visible() != 0;
}

void KeyboardHud() {
    HudChip chips[8];
    int chip_count = 0;
    auto add_chip = [&](std::initializer_list<const char*> keys, const char* label) {
        if (chip_count >= int(std::size(chips))) return;
        HudChip& c = chips[chip_count++];
        c.label = label;
        c.key_count = 0;
        for (const char* k : keys) {
            if (c.key_count < 4) c.keys[c.key_count++] = MakeKeycap(k);
        }
    };
    const bool map_active = runtime_pad_map_active() != 0;
    char cross_key[48] = "Space", circle_key[48] = "Left Shift", options_key[48] = "Return";
    if (!map_active) {
        FirstBinding(0, cross_key, sizeof(cross_key));
        FirstBinding(1, circle_key, sizeof(circle_key));
        FirstBinding(10, options_key, sizeof(options_key));
        if (!cross_key[0]) std::snprintf(cross_key, sizeof(cross_key), "Space");
        if (!circle_key[0]) std::snprintf(circle_key, sizeof(circle_key), "Left Shift");
        if (!options_key[0]) std::snprintf(options_key, sizeof(options_key), "Return");
        add_chip({"W", "A", "S", "D"}, "Navigate");
        add_chip({cross_key}, "Confirm");
        add_chip({circle_key}, "Back");
        add_chip({options_key}, "Options");
        add_chip({"Tab"}, "Touchpad");
        add_chip({"F1"}, "Keys");
    } else {
        FirstBinding(10, options_key, sizeof(options_key));
        if (!options_key[0]) std::snprintf(options_key, sizeof(options_key), "Return");
        add_chip({"@MOUSE"}, "Cursor");
        add_chip({"@LMB"}, "Select");
        add_chip({"@RMB"}, "Back");
        add_chip({"@LEFT", "@UP", "@DOWN", "@RIGHT"}, "Camera");
        add_chip({options_key}, "Options");
        add_chip({"F1"}, "Keys");
    }

    const ImGuiViewport* viewport = ImGui::GetMainViewport();
    const float pad_x = 11.0f * base_scale, pad_y = 7.0f * base_scale;
    const float h = ImGui::GetFontSize() * 1.5f;
    const float gap = h * 0.95f;
    const float row_gap = h * 0.40f;
    const float avail = viewport->WorkSize.x * 0.88f - pad_x * 2.0f;
    int row_of[8] = {};
    float row_w[2] = {0.0f, 0.0f};
    int rows = 1;
    for (int i = 0; i < chip_count; ++i) {
        const float w = HudChipWidth(chips[i], h);
        if (row_w[rows - 1] > 0.0f && row_w[rows - 1] + gap + w > avail && rows < 2) ++rows;
        if (row_w[rows - 1] > 0.0f) row_w[rows - 1] += gap;
        row_of[i] = rows - 1;
        row_w[rows - 1] += w;
    }
    float content_w = 0.0f;
    for (int r = 0; r < rows; ++r) content_w = std::max(content_w, row_w[r]);
    const float content_h = rows * h + (rows - 1) * row_gap;

    ImGui::PushStyleVar(ImGuiStyleVar_WindowPadding, ImVec2(pad_x, pad_y));
    ImGui::PushStyleVar(ImGuiStyleVar_WindowRounding, 10.0f * base_scale);
    ImGui::PushStyleVar(ImGuiStyleVar_WindowBorderSize, 0.0f);
    ImGui::PushStyleVar(ImGuiStyleVar_ItemSpacing, ImVec2(0.0f, 0.0f));
    ImGui::PushStyleColor(ImGuiCol_WindowBg, ImVec4(0.025f, 0.040f, 0.075f, 0.78f));
    ImGui::SetNextWindowPos(ImVec2(viewport->WorkPos.x + viewport->WorkSize.x * 0.5f,
                                   viewport->WorkPos.y + viewport->WorkSize.y - 16.0f * base_scale),
                            ImGuiCond_Always, ImVec2(0.5f, 1.0f));
    ImGui::Begin("##keyboard_bar", nullptr,
                 ImGuiWindowFlags_NoDecoration | ImGuiWindowFlags_AlwaysAutoResize |
                     ImGuiWindowFlags_NoInputs | ImGuiWindowFlags_NoNav |
                     ImGuiWindowFlags_NoFocusOnAppearing | ImGuiWindowFlags_NoSavedSettings);
    const ImVec2 origin = ImGui::GetCursorScreenPos();
    ImGui::Dummy(ImVec2(content_w, content_h));
    ImDrawList* dl = ImGui::GetWindowDrawList();
    float row_x[2] = {origin.x, origin.x};
    for (int i = 0; i < chip_count; ++i) {
        const int r = row_of[i];
        if (row_x[r] > origin.x) row_x[r] += gap;
        DrawHudChip(dl, ImVec2(row_x[r], origin.y + r * (h + row_gap)), h, chips[i]);
        row_x[r] += HudChipWidth(chips[i], h);
    }
    const ImVec2 wpos = ImGui::GetWindowPos(), wsize = ImGui::GetWindowSize();
    dl->AddRect(wpos, ImVec2(wpos.x + wsize.x, wpos.y + wsize.y), IM_COL32(214, 174, 102, 135),
                10.0f * base_scale, 0, 1.4f);
    ImGui::End();
    ImGui::PopStyleColor();
    ImGui::PopStyleVar(4);
}

} // namespace

void Init(VkFormat format, u32 image_count) {
    std::scoped_lock lock{imgui_mutex};
    if (initialized) {
        return;
    }
    IMGUI_CHECKVERSION();
    ImGui::CreateContext();
    ImGuiIO& io = ImGui::GetIO();
    io.IniFilename = nullptr; // window positions are not kept
    io.ConfigFlags |= ImGuiConfigFlags_NavEnableKeyboard | ImGuiConfigFlags_NavEnableGamepad;
    io.BackendFlags |= ImGuiBackendFlags_HasGamepad;
    io.BackendPlatformName = "vw";

    ImGui::StyleColorsDark();
    ImGuiStyle& style = ImGui::GetStyle();
    style.WindowRounding = 6.0f;
    style.FrameRounding = 4.0f;
    style.GrabRounding = 4.0f;
    style.Colors[ImGuiCol_WindowBg].w = 0.92f;

    ImFontConfig font_config;
    font_config.FontDataOwnedByAtlas = false;
    io.Fonts->AddFontFromMemoryTTF(const_cast<unsigned char*>(vw_font_ttf),
                                   int(vw_font_ttf_end - vw_font_ttf), 18.0f, &font_config);

    ImGui_ImplVulkan_LoadFunctions(
        Platform::vk.api_version,
        [](const char* name, void*) { return vkGetInstanceProcAddr(Platform::vk.instance, name); }, nullptr);

    const VkFormat color_format = format;
    ImGui_ImplVulkan_InitInfo info{};
    info.ApiVersion = Platform::vk.api_version;
    info.Instance = Platform::vk.instance;
    info.PhysicalDevice = Platform::vk.physical;
    info.Device = Platform::vk.device;
    info.QueueFamily = Platform::vk.family;
    info.Queue = Platform::vk.queue;
    // Font atlas plus the save list pictures (up to 33, and a closed list's until freed).
    info.DescriptorPoolSize = 128;
    info.MinImageCount = std::max(image_count, 2u);
    info.ImageCount = std::max(image_count, 2u);
    info.UseDynamicRendering = true;
    info.PipelineInfoMain.PipelineRenderingCreateInfo = {
        .sType = VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO_KHR,
        .colorAttachmentCount = 1,
        .pColorAttachmentFormats = &color_format,
    };
    if (!ImGui_ImplVulkan_Init(&info)) {
        std::printf("Overlay: ImGui Vulkan backend init failed\n");
        ImGui::DestroyContext();
        return;
    }
    initialized = true;
    std::printf("Overlay: menu ready (Insert or R3+L2)\n");
}

void UpdateTextInput(SDL_Window* window) {
    bool want = false;
    {
        std::scoped_lock lock{imgui_mutex};
        want = initialized && menu_open && ImGui::GetIO().WantTextInput;
    }
    if (want != SDL_TextInputActive(window)) {
        if (want) {
            SDL_StartTextInput(window);
        } else {
            SDL_StopTextInput(window);
        }
    }
}

// imgui_mutex held. The backend frees a texture some frames after its last use.
void RetireChoiceTextures() {
    for (ImTextureData* tex : choice_textures) {
        if (tex) {
            tex->WantDestroyNextFrame = true;
            choice_retired.push_back(tex);
        }
    }
    choice_textures.clear();
    choice_pictures.clear();
    choice_retiring = !choice_retired.empty();
}

// imgui_mutex held, before NewFrame: new pictures become textures, destroyed ones are freed.
void UpdateChoiceTextures() {
    if (!choice_pictures.empty()) {
        choice_textures.assign(choice_pictures.size(), nullptr);
        for (size_t i = 0; i < choice_pictures.size(); ++i) {
            const VwPng::Image& picture = choice_pictures[i];
            if (picture.rgba.empty()) {
                continue;
            }
            ImTextureData* tex = IM_NEW(ImTextureData)();
            tex->Create(ImTextureFormat_RGBA32, picture.width, picture.height);
            std::memcpy(tex->GetPixels(), picture.rgba.data(), picture.rgba.size());
            ImGui::RegisterUserTexture(tex);
            choice_textures[i] = tex;
        }
        choice_pictures.clear();
    }
    std::erase_if(choice_retired, [](ImTextureData* tex) {
        if (tex->Status != ImTextureStatus_Destroyed) {
            return false;
        }
        ImGui::UnregisterUserTexture(tex);
        IM_DELETE(tex);
        return true;
    });
    choice_retiring = !choice_retired.empty();
}

// The save list takes the keys and buttons that move and confirm; the rest stays with the game
// (held neutral by CapturesInput).
bool HandleChoiceEvent(const SDL_Event& event) {
    int move = 0, finish = 0; // finish: 1 accept, 2 cancel
    if (event.type == SDL_EVENT_KEY_DOWN) {
        const SDL_Keycode key = event.key.key;
        move = key == SDLK_UP || key == SDLK_W ? -1 : key == SDLK_DOWN || key == SDLK_S ? 1 : 0;
        finish = key == SDLK_RETURN || key == SDLK_KP_ENTER || key == SDLK_SPACE ? 1
                 : key == SDLK_ESCAPE || key == SDLK_BACKSPACE                   ? 2
                                                                                 : 0;
    } else if (event.type == SDL_EVENT_GAMEPAD_BUTTON_DOWN) {
        const u8 button = event.gbutton.button;
        move = button == SDL_GAMEPAD_BUTTON_DPAD_UP ? -1 : button == SDL_GAMEPAD_BUTTON_DPAD_DOWN ? 1 : 0;
        finish = button == SDL_GAMEPAD_BUTTON_SOUTH ? 1 : button == SDL_GAMEPAD_BUTTON_EAST ? 2 : 0;
    } else {
        return event.type == SDL_EVENT_KEY_UP || event.type == SDL_EVENT_GAMEPAD_BUTTON_UP;
    }
    const int count = int(choice_items.size());
    if (move && count) {
        choice_index = (choice_index + move + count) % count;
    }
    if (finish) {
        choice_result = finish == 1 && count ? choice_index : -2;
        choice_active = false;
        RetireChoiceTextures();
    }
    return true;
}

bool HandleEvent(const SDL_Event& event) {
    std::scoped_lock lock{imgui_mutex};
    if (!initialized) {
        return false;
    }
    if (choice_active && !menu_open) {
        return HandleChoiceEvent(event);
    }
    if (binding_button >= 0) {
        if (!menu_open) {
            binding_button = -1;
        } else if (HandleBindingEvent(event)) {
            return true;
        }
    }
    ImGuiIO& io = ImGui::GetIO();
    const bool is_open = menu_open;
    switch (event.type) {
    case SDL_EVENT_KEY_DOWN:
    case SDL_EVENT_KEY_UP: {
        const bool down = event.type == SDL_EVENT_KEY_DOWN;
        if (down && !event.key.repeat && event.key.key == SDLK_F1 && !is_open) {
            key_legend_open = !key_legend_open;
            key_hint_until = {};
            return true;
        }
        if (down && !event.key.repeat && event.key.key == SDLK_F2 && !is_open) {
            runtime_pad_keyboard_hud_toggle();
            key_hint_until = {};
            return true;
        }
        if (down && !event.key.repeat && !key_hint_shown && !is_open) {
            key_hint_shown = true;  // once a session, at the first key press
            key_hint_until = std::chrono::steady_clock::now() + std::chrono::seconds(8);
        }
        if (down && !event.key.repeat &&
            (event.key.key == SDLK_INSERT || (is_open && event.key.key == SDLK_ESCAPE))) {
            SetOpen(event.key.key == SDLK_INSERT ? !is_open : false);
            return true;
        }
        if (!is_open) {
            return false;
        }
        io.AddKeyEvent(ImGuiMod_Ctrl, (event.key.mod & SDL_KMOD_CTRL) != 0);
        io.AddKeyEvent(ImGuiMod_Shift, (event.key.mod & SDL_KMOD_SHIFT) != 0);
        io.AddKeyEvent(ImGuiMod_Alt, (event.key.mod & SDL_KMOD_ALT) != 0);
        if (const ImGuiKey key = KeyFromSdl(event.key.key); key != ImGuiKey_None) {
            io.AddKeyEvent(key, down);
        }
        return true;
    }
    case SDL_EVENT_GAMEPAD_BUTTON_DOWN:
    case SDL_EVENT_GAMEPAD_BUTTON_UP: {
        const bool down = event.type == SDL_EVENT_GAMEPAD_BUTTON_DOWN;
        const u8 button = event.gbutton.button;
        // R3+L2 opens the menu: L3+R3 is a game action in many games.
        if (button == SDL_GAMEPAD_BUTTON_RIGHT_STICK) {
            r3_down = down;
            if (down && l2_down) {
                SetOpen(!is_open);
                return true;
            }
        }
        if (!is_open) {
            return false;
        }
        if (const ImGuiKey key = KeyFromGamepad(button); key != ImGuiKey_None) {
            io.AddKeyEvent(key, down);
        }
        return true;
    }
    case SDL_EVENT_GAMEPAD_AXIS_MOTION: {
        if (event.gaxis.axis == SDL_GAMEPAD_AXIS_LEFT_TRIGGER) {
            const bool down = event.gaxis.value > 16000;
            if (down && !l2_down && r3_down) {
                l2_down = true;
                SetOpen(!is_open);
                return true;
            }
            l2_down = down;
        }
        return false;
    }
    case SDL_EVENT_TEXT_INPUT: {
        // Typed characters (Ctrl+click on a slider, a text field): key events alone erase but
        // do not type. SDL sends them while text input is on (UpdateTextInput).
        if (!is_open) {
            return false;
        }
        io.AddInputCharactersUTF8(event.text.text);
        return true;
    }
    case SDL_EVENT_MOUSE_MOTION: {
        if (!is_open) {
            return false;
        }
        const float density = PixelDensity(event.motion.windowID);
        io.AddMousePosEvent(event.motion.x * density, event.motion.y * density);
        return true;
    }
    case SDL_EVENT_MOUSE_BUTTON_DOWN:
    case SDL_EVENT_MOUSE_BUTTON_UP: {
        if (!is_open) {
            return false;
        }
        const int button = event.button.button == SDL_BUTTON_LEFT    ? 0
                           : event.button.button == SDL_BUTTON_RIGHT  ? 1
                           : event.button.button == SDL_BUTTON_MIDDLE ? 2
                                                                      : -1;
        if (button >= 0) {
            io.AddMouseButtonEvent(button, event.type == SDL_EVENT_MOUSE_BUTTON_DOWN);
        }
        return true;
    }
    case SDL_EVENT_MOUSE_WHEEL:
        if (!is_open) {
            return false;
        }
        io.AddMouseWheelEvent(event.wheel.x, event.wheel.y);
        return true;
    default:
        return false;
    }
}

// After "Apply and restart", the new options are kept once the game has shown about ten
// seconds of frames after loading (run.py restores the previous ones otherwise).
void ConfirmRestart() {
    static u32 frames = 0;
    auto& s = VwSettings::Get();
    if (!s.restart_unconfirmed || ++frames < 600) {
        return;
    }
    s.restart_unconfirmed = false;
    VwSettings::Save();
    std::puts("Settings: graphics options confirmed after restart");
}

bool Visible() {
    const auto& s = VwSettings::Get();
    return initialized && (menu_open || text_entry_active || choice_active ||
                           choice_retiring || s.show_fps || key_legend_open || KeyHintShowing() ||
                           KeyboardHudShowing());
}

bool CapturesInput() {
    return menu_open || text_entry_active || choice_active;
}

void BeginChoice(const std::string& title, const std::vector<std::string>& items,
                 std::vector<VwPng::Image> pictures, int focus) {
    std::scoped_lock lock{imgui_mutex};
    RetireChoiceTextures();
    choice_pictures = std::move(pictures);
    choice_pictures.resize(items.size());
    choice_title = title;
    choice_items = items;
    choice_index = focus >= 0 && focus < int(items.size()) ? focus : 0;
    choice_result = -1;
    choice_active = true;
}

int PollChoice() {
    return choice_result;
}

void SetTextEntry(bool active, const std::string& prompt, const std::string& text) {
    std::scoped_lock lock{imgui_mutex};
    text_entry_active = active;
    text_entry_prompt = prompt;
    text_entry_text = text;
}

void NotePresent() {
    const auto now = std::chrono::steady_clock::now();
    const float ms = std::chrono::duration<float, std::milli>(now - last_present).count();
    last_present = now;
    last_frame_ms = ms;
    if (ms > 0.0f && ms < 1000.0f) {
        frame_ms_avg = frame_ms_avg == 0.0f ? ms : frame_ms_avg * 0.95f + ms * 0.05f;
    }
    // VW_FPS_LOG=1: one line per second with the frames presented and the mean interval.
    static const bool fps_log = [] {
        const char* v = std::getenv("VW_FPS_LOG");
        return v && v[0] && v[0] != '0';
    }();
    if (fps_log) {
        static auto window_start = now;
        static int window_frames = 0;
        ++window_frames;
        const float window_s = std::chrono::duration<float>(now - window_start).count();
        if (window_s >= 1.0f) {
            std::fprintf(stderr, "[fps] %.1f (%.2f ms)\n", window_frames / window_s,
                         window_s * 1000.0f / window_frames);
            window_start = now;
            window_frames = 0;
        }
    }
}

void Render(VkCommandBuffer cmdbuf, VkImageView view, VkExtent2D extent) {
    const float ms = last_frame_ms;
    ConfirmRestart();
    if (!Visible()) {
        return;
    }
    std::scoped_lock lock{imgui_mutex};
    ImGuiIO& io = ImGui::GetIO();
    io.DisplaySize = ImVec2(float(extent.width), float(extent.height));
    io.DeltaTime = ms > 0.0f && ms < 1000.0f ? ms / 1000.0f : 1.0f / 60.0f;
    // UI scale follows the display height (1080p = 1).
    const float scale = std::max(float(extent.height) / 1080.0f, 0.75f);
    if (std::abs(scale - base_scale) > 0.01f) {
        ImGuiStyle& style = ImGui::GetStyle();
        style.ScaleAllSizes(scale / base_scale);
        style.FontScaleMain = scale;
        base_scale = scale;
    }

    UpdateChoiceTextures();
    ImGui_ImplVulkan_NewFrame();
    ImGui::NewFrame();
    if (menu_open) {
        Menu();
    }
    if (VwSettings::Get().show_fps && !menu_open) {
        FpsCounter();
    }
    if (text_entry_active) {
        TextEntryBox();
    }
    if (choice_active && !menu_open) {
        ChoiceBox();
    }
    if (key_legend_open && !menu_open) {
        KeyLegend();
    } else if (KeyHintShowing() && !menu_open && !KeyboardHudShowing()) {
        KeyHint();
    }
    if (KeyboardHudShowing() && !menu_open && !text_entry_active && !choice_active && !key_legend_open) {
        KeyboardHud();
    }
    ImGui::Render();

    const VkRenderingAttachmentInfo attachment{
        .sType = VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO,
        .imageView = view,
        .imageLayout = VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL,
        .loadOp = VK_ATTACHMENT_LOAD_OP_LOAD,
        .storeOp = VK_ATTACHMENT_STORE_OP_STORE,
    };
    const VkRenderingInfo rendering{
        .sType = VK_STRUCTURE_TYPE_RENDERING_INFO,
        .renderArea = {{0, 0}, extent},
        .layerCount = 1,
        .colorAttachmentCount = 1,
        .pColorAttachments = &attachment,
    };
    vkCmdBeginRendering(cmdbuf, &rendering);
    {
        // Font atlas uploads submit to the graphics queue themselves.
        std::scoped_lock submit_lock{Platform::queue_mutex};
        ImGui_ImplVulkan_RenderDrawData(ImGui::GetDrawData(), cmdbuf);
    }
    vkCmdEndRendering(cmdbuf);
}

} // namespace VwOverlay

extern "C" void vwgpu_quit(void) {
    VwSettings::Save();
    SDL_Event quit{};
    quit.type = SDL_EVENT_QUIT;
    SDL_PushEvent(&quit);
}
