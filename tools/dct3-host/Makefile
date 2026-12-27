# Builds dct3-host against a checkout of djr-747/nokia-dct3-emulator.
#   make ENGINE=~/dct3/nokia-dct3-emulator
ENGINE ?= $(HOME)/dct3/nokia-dct3-emulator
CC ?= cc
OUT ?= build
# The engine's own browser source list (HLE DSP), minus the shell that host.c includes.
ENGINE_SRCS := $(filter-out src/web/main.c,$(shell $(MAKE) -s -C $(ENGINE) -pn web-hle WEB_COSIM=1 WEB_HLE=1 2>/dev/null | sed -n 's/^APP_SRCS := //p' | head -1))
CFLAGS ?= -O2 -g
FLAGS := -std=gnu11 -Wall -Wno-unused-function -Wno-return-type \
  -I$(CURDIR)/stub -I$(ENGINE)/src -I$(ENGINE)/tools -I$(ENGINE)/third_party/mgba-arm/include \
  -I$(ENGINE)/src/dsp/c54x -DC54X_DIAGNOSTIC_BUILD=0 -DDCT3_WEB_COSIM=1 -DDCT3_WEB_HLE=1 -DENABLE_DEBUGGERS
CORE_SRCS := $(addprefix third_party/mgba-arm/src/arm/,decoder-arm.c decoder.c isa-arm.c arm.c isa-thumb.c decoder-thumb.c)
OBJS := $(patsubst %.c,$(OUT)/obj/%.o,$(ENGINE_SRCS) $(CORE_SRCS))

$(OUT)/dct3-host: host.c native_stubs.c $(OBJS)
	$(CC) $(CFLAGS) $(FLAGS) host.c native_stubs.c $(OBJS) -o $@ -lm

$(OUT)/obj/%.o: $(ENGINE)/%.c
	@mkdir -p $(dir $@)
	$(CC) $(CFLAGS) $(FLAGS) -c $< -o $@

clean:
	rm -rf $(OUT)
.PHONY: clean
