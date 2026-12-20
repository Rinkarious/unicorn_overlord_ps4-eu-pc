# Fallback renderer patch

`shadps4-fill-shader-clear-fix.patch` applies to the upstream
[`shadps4-edition`](https://github.com/hachi23/unicorn_overlord_pc/tree/shadps4-edition) branch
and disables the `FillShaderClear` HLE fast path by default, fixing the white bloom dome in the
Europe prologue. Set `VW_FILL_SHADER_CLEAR=1` only for diagnostics/performance experiments.

```bash
git clone -b shadps4-edition https://github.com/hachi23/unicorn_overlord_pc.git
git -C unicorn_overlord_pc apply "<path-to-this-repo>/patches/shadps4-fill-shader-clear-fix.patch"
```

The fallback runtime is optional; the default native EU renderer uses the verified address map
in `upstream/tools/re/`.
