/* Native stand-in for the Emscripten header used by the engine's web shell (src/web). */
#ifndef DCT3_HOST_EMSCRIPTEN_STUB_H
#define DCT3_HOST_EMSCRIPTEN_STUB_H
#define EMSCRIPTEN_KEEPALIVE
/* JavaScript helpers have no native side: they return zero and do nothing. */
#define EM_JS(ret, name, params, ...) ret name params { return (ret)0; }
#define EM_ASM(...) ((void)0)
#define EM_ASM_INT(...) 0
#define EM_ASM_DOUBLE(...) 0.0
#endif
