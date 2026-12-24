
ifeq ($(OS),win)
# This version is only used for Windows. Linux and macOS use the library provided by their system.
#
# When updating the library remove everything except the "include" directory and the "lib" directory.

CURL_SRCS := $(wildcard $(PATH_INTERNAL_C)/parts/network/http/curl/lib/*.c \
	$(PATH_INTERNAL_C)/parts/network/http/curl/lib/curlx/*.c \
	$(PATH_INTERNAL_C)/parts/network/http/curl/lib/vauth/*.c \
	$(PATH_INTERNAL_C)/parts/network/http/curl/lib/vdns/*.c \
	$(PATH_INTERNAL_C)/parts/network/http/curl/lib/vquic/*.c \
	$(PATH_INTERNAL_C)/parts/network/http/curl/lib/vssh/*.c \
	$(PATH_INTERNAL_C)/parts/network/http/curl/lib/vtls/*.c)

CURL_INCLUDES := -I$(PATH_INTERNAL_C)/parts/network/http/curl/include

CURL_OBJS := $(patsubst $(PATH_INTERNAL_C)/%.c,$(OBJ_C)/%.o,$(CURL_SRCS))

CURL_LIB := $(OBJ_C)/parts/network/http/libcurl.a

CURL_CFLAGS := -DBUILDING_LIBCURL -DCURL_STATICLIB -DHTTP_ONLY -DUSE_SCHANNEL -DUSE_WINDOWS_SSPI

# QB64Rust: for curl's own files only. The settings in lib/curl_config.h and curl's private headers stay out of the
# program's C++, which gets CURL_CFLAGS and CURL_INCLUDES below.
CURL_LIB_CFLAGS := $(CURL_INCLUDES) -I$(PATH_INTERNAL_C)/parts/network/http/curl/lib $(CURL_CFLAGS) -DHAVE_CONFIG_H

$(OBJ_C)/parts/network/http/curl/lib/%.o: $(PATH_INTERNAL_C)/parts/network/http/curl/lib/%.c
	$(CC) -O3 $(CFLAGS) $(CURL_LIB_CFLAGS) -w $< -c -o $@

$(OBJ_C)/parts/network/http/curl/lib/curlx/%.o: $(PATH_INTERNAL_C)/parts/network/http/curl/lib/curlx/%.c
	$(CC) -O3 $(CFLAGS) $(CURL_LIB_CFLAGS) -w $< -c -o $@

$(OBJ_C)/parts/network/http/curl/lib/vauth/%.o: $(PATH_INTERNAL_C)/parts/network/http/curl/lib/vauth/%.c
	$(CC) -O3 $(CFLAGS) $(CURL_LIB_CFLAGS) -w $< -c -o $@

$(OBJ_C)/parts/network/http/curl/lib/vdns/%.o: $(PATH_INTERNAL_C)/parts/network/http/curl/lib/vdns/%.c
	$(CC) -O3 $(CFLAGS) $(CURL_LIB_CFLAGS) -w $< -c -o $@

$(OBJ_C)/parts/network/http/curl/lib/vquic/%.o: $(PATH_INTERNAL_C)/parts/network/http/curl/lib/vquic/%.c
	$(CC) -O3 $(CFLAGS) $(CURL_LIB_CFLAGS) -w $< -c -o $@

$(OBJ_C)/parts/network/http/curl/lib/vssh/%.o: $(PATH_INTERNAL_C)/parts/network/http/curl/lib/vssh/%.c
	$(CC) -O3 $(CFLAGS) $(CURL_LIB_CFLAGS) -w $< -c -o $@

$(OBJ_C)/parts/network/http/curl/lib/vtls/%.o: $(PATH_INTERNAL_C)/parts/network/http/curl/lib/vtls/%.c
	$(CC) -O3 $(CFLAGS) $(CURL_LIB_CFLAGS) -w $< -c -o $@

# QB64Rust: ar only adds and replaces, so an archive of an earlier curl would keep the objects of files this one no longer
# has, and a program would not link ("duplicate symbol: curl_share_init").
$(CURL_LIB): $(CURL_OBJS)
	$(if $(wildcard $@),$(RM) $(call FIXPATH,$@))
	$(AR) rcs $@ $(CURL_OBJS)

CLEAN_LIST += $(CURL_LIB) $(CURL_OBJS)

CURL_EXE_LIBS := $(CURL_LIB)

CURL_CXXFLAGS += $(CURL_CFLAGS)
CURL_CXXFLAGS += $(CURL_INCLUDES)

CURL_CXXLIBS += -lcrypt32 -lbcrypt -lwldap32 -lws2_32 -lsecur32 -liphlpapi

else

CURL_EXE_LIBS :=
CURL_CXXLIBS :=
CURL_CXXLIBS += -lcurl

endif
