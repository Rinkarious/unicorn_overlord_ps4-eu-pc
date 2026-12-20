#define _GNU_SOURCE
#include <assert.h>
#include <stdlib.h>
#include <unistd.h>
#include "../src/runtime_pad.c"

#ifdef _WIN32
/* MinGW has no POSIX setenv/unsetenv: use the CRT's environment calls. */
static int test_setenv(const char *name, const char *value, int overwrite) {
    (void)overwrite;
    return _putenv_s(name, value);
}
static int test_unsetenv(const char *name) { return _putenv_s(name, ""); }
#define setenv test_setenv
#define unsetenv test_unsetenv
#endif

static int capture, dead_zone=15;
int vwgpu_stick_dead_zone(void) { return dead_zone; }
int vwgpu_overlay_captures_input(void) { return capture; }
int vwgpu_setting_text(const char *key, char *out, uint64_t size) { (void)key; (void)out; (void)size; return 0; }
uintptr_t runtime_lookup(const RuntimeExport *table, size_t count, const char *name) {
    (void)table; (void)count; (void)name;
    return 0;
}

static void inject(const char *path, const char *tokens) {
    FILE *f=fopen(path,"w");
    assert(f);
    fputs(tokens,f);
    fclose(f);
    usleep(25000);
}

int main(void) {
#ifdef _WIN32
    _set_error_mode(_OUT_TO_STDERR); /* assertion failures print to stderr instead of a dialog */
    char path[512];
    const char *temp=getenv("TEMP");
    if (!temp || !*temp) temp=getenv("TMP");
    assert(snprintf(path,sizeof(path),"%s\\vw-pad-test-XXXXXX",temp && *temp ? temp : ".")<(int)sizeof(path));
#else
    char path[]="/tmp/vw-pad-test-XXXXXX";
#endif
    int fd=mkstemp(path);
    assert(fd>=0);
    close(fd);
    setenv("VW_PAD_FILE",path,1);
    setenv("SDL_VIDEODRIVER","dummy",1);
    /* Only the virtual test controller is a gamepad, whatever is plugged in. */
    SDL_SetHint(SDL_HINT_GAMECONTROLLER_IGNORE_DEVICES_EXCEPT,"0x1d50/0x6189");
    assert(SDL_Init(SDL_INIT_VIDEO|SDL_INIT_GAMEPAD));
    assert(pad_init()==0 && pad_open(1,0,0,NULL)==1);
    PadData data;
    inject(path,"cross l3 touchpad_left");
    assert(pad_read_state(1,&data)==0);
    assert((data.buttons & (BTN_CROSS|BTN_L3|BTN_TOUCHPAD))==(BTN_CROSS|BTN_L3|BTN_TOUCHPAD));
    assert(data.touch_count==1 && data.touches[0].x==480 && data.touches[0].y==471);
    inject(path,"touchpad_right");
    assert(pad_read_state(1,&data)==0 && data.touch_count==1 && data.touches[0].x==1440);
    inject(path,"");
    assert(pad_read_state(1,&data)==0 && data.buttons==0 && data.touch_count==0);

    SDL_VirtualJoystickTouchpadDesc touch={.nfingers=2};
    SDL_VirtualJoystickDesc desc;
    SDL_INIT_INTERFACE(&desc);
    desc.type=SDL_JOYSTICK_TYPE_GAMEPAD;
    desc.naxes=SDL_GAMEPAD_AXIS_COUNT;
    desc.nbuttons=SDL_GAMEPAD_BUTTON_COUNT;
    desc.button_mask=(1u<<SDL_GAMEPAD_BUTTON_COUNT)-1;
    desc.axis_mask=(1u<<SDL_GAMEPAD_AXIS_COUNT)-1;
    desc.name="vw test controller";
    desc.vendor_id=0x1d50;
    desc.product_id=0x6189;
    desc.ntouchpads=1;
    desc.touchpads=&touch;
    SDL_JoystickID id=SDL_AttachVirtualJoystick(&desc);
    assert(id!=0);
    SDL_Joystick *joystick=SDL_OpenJoystick(id);
    assert(joystick);
    assert(SDL_SetJoystickVirtualTouchpad(joystick,0,0,true,0.75f,0.5f,1.0f));
    assert(SDL_SetJoystickVirtualTouchpad(joystick,0,1,true,0.25f,1.0f,1.0f));
    assert(SDL_SetJoystickVirtualButton(joystick,SDL_GAMEPAD_BUTTON_TOUCHPAD,true));
    SDL_UpdateJoysticks();
    SDL_UpdateGamepads();
    assert(pad_read_state(1,&data)==0);
    assert(gamepad && data.touch_count==2 && (data.buttons & BTN_TOUCHPAD));
    assert(data.touches[0].x==1439 && data.touches[0].y==471 && data.touches[0].id==0);
    assert(data.touches[1].x==480 && data.touches[1].y==942 && data.touches[1].id==1);
    capture=1;
    assert(pad_read_state(1,&data)==0 && data.touch_count==0 && data.buttons==0);
    capture=0;
    assert(SDL_SetJoystickVirtualTouchpad(joystick,0,0,false,0,0,0));
    assert(SDL_SetJoystickVirtualTouchpad(joystick,0,1,false,0,0,0));
    SDL_UpdateJoysticks();
    SDL_UpdateGamepads();
    assert(pad_read_state(1,&data)==0 && data.touch_count==1 && data.touches[0].x==480);

    /* Sticks: a stick resting off centre inside the dead zone reads centred (issue #28); past it
     * the travel is rescaled, so a full push still reaches the edge. */
    uint8_t x, y;
    stick(3500,-2500,15,&x,&y);
    assert(x==128 && y==128);
    stick(32767,0,15,&x,&y);
    assert(x==255 && y==128);
    stick(-32768,0,15,&x,&y);
    assert(x==0 && y==128);
    stick(0,-6500,15,&x,&y);
    assert(x==128 && y==120);
    stick(4000,-3000,0,&x,&y);
    assert(x==143 && y==116);
    assert(SDL_SetJoystickVirtualAxis(joystick,SDL_GAMEPAD_AXIS_LEFTX,3000));
    assert(SDL_SetJoystickVirtualAxis(joystick,SDL_GAMEPAD_AXIS_RIGHTY,32767));
    SDL_UpdateJoysticks();
    SDL_UpdateGamepads();
    assert(pad_read_state(1,&data)==0 && data.left_x==128 && data.left_y==128 && data.right_y==255);
    dead_zone=0;
    assert(pad_read_state(1,&data)==0 && data.left_x>128);
    dead_zone=15;
    SDL_CloseJoystick(joystick);
    if (gamepad) SDL_CloseGamepad(gamepad);
    gamepad=NULL;
    assert(SDL_DetachVirtualJoystick(id));
    /* Scripted mouse motion arrives once, in window points, with the scripted window's size; a
     * nudge tilts the left stick toward the motion for two reads, then lets go. */
    float dx, dy;
    int window_w, window_h;
    inject(path,"mouse=12,-3");
    runtime_mouse_take(&dx,&dy,&window_w,&window_h);
    assert(dx==12.0f && dy==-3.0f && window_w==1381 && window_h==776);
    runtime_mouse_take(&dx,&dy,&window_w,&window_h);
    assert(dx==0.0f && dy==0.0f);
    inject(path,"");
    runtime_mouse_nudge(1.0f,0.0f);
    assert(pad_read_state(1,&data)==0 && data.left_x==188 && data.left_y==128);
    assert(pad_read_state(1,&data)==0 && data.left_x==188);
    assert(pad_read_state(1,&data)==0 && data.left_x==128);
    /* Mouse menu navigation: travel pushes a virtual left stick. One threshold (24 points)
     * holds it pushed for one 150 ms step without D-pad pulses; equal reverse travel cancels the
     * hold; a longer travel holds longer and decays back to centre. */
    inject(path,"mouse=24,0");
    assert(pad_read_state(1,&data)==0 && data.left_x==255 && data.left_y==128);
    assert(!(data.buttons & (BTN_UP|BTN_DOWN|BTN_LEFT|BTN_RIGHT)));
    assert(pad_read_state(1,&data)==0 && data.left_x==255 && data.left_y==128);
    inject(path,"mouse=-24,0");
    assert(pad_read_state(1,&data)==0 && data.left_x==128 && data.left_y==128);
    inject(path,"");
    usleep(150000);
    assert(pad_read_state(1,&data)==0 && data.left_x==128 && data.left_y==128);
    inject(path,"mouse=0,72"); /* three steps: 450 ms of downward stick */
    assert(pad_read_state(1,&data)==0 && data.left_y==255 && data.left_x==128);
    usleep(500000);
    assert(pad_read_state(1,&data)==0 && data.left_y==128 && data.left_x==128);
    inject(path,"");
    usleep(30000);
    /* Wheel notches stay D-pad pulses with their own cooldown. */
    runtime_pad_mouse_wheel(1.0f);
    assert(pad_read_state(1,&data)==0 && (data.buttons & BTN_UP));
    assert(pad_read_state(1,&data)==0 && !(data.buttons & BTN_UP));
    usleep(150000);
    runtime_pad_mouse_wheel(-1.0f);
    assert(pad_read_state(1,&data)==0 && (data.buttons & BTN_DOWN));
    assert(pad_read_state(1,&data)==0 && !(data.buttons & BTN_DOWN));
    setenv("VW_BUTTON_ICONS","playstation",1);
    assert(button_icons_style(NULL)==0);
    setenv("VW_BUTTON_ICONS","xbox",1);
    assert(button_icons_style(NULL)==1);
    setenv("VW_BUTTON_ICONS","nintendo",1);
    assert(button_icons_style(NULL)==2);
    setenv("VW_BUTTON_ICONS","keyboard",1);
    assert(button_icons_style(NULL)==1);
    unsetenv("VW_BUTTON_ICONS");
    /* Keyboard icon bar: visible while keyboard/mouse is active, toggled by F2. */
    setenv("VW_KEYBOARD_HUD","1",1);
    assert(runtime_pad_keyboard_hud_visible()==1);
    runtime_pad_keyboard_hud_toggle();
    assert(runtime_pad_keyboard_hud_visible()==0);
    runtime_pad_keyboard_hud_toggle();
    assert(runtime_pad_keyboard_hud_visible()==1);
    unsetenv("VW_KEYBOARD_HUD");
    SDL_Quit();
    unlink(path);
    puts("PASS: pad ABI, debug camera chord, left/right clicks, SDL touch coordinates, overlay capture, scripted mouse, stick nudge, virtual left-stick menu mouse, wheel, button icons, keyboard icon bar");
}
