// Struct sizes as the compiled libwebp headers define them, so a test can
// hold the Rust declarations to the same layout.

#include <stddef.h>

#include "src/webp/encode.h"

size_t scryer_webp_sizeof_config(void) { return sizeof(WebPConfig); }
size_t scryer_webp_sizeof_picture(void) { return sizeof(WebPPicture); }
size_t scryer_webp_sizeof_aux_stats(void) { return sizeof(WebPAuxStats); }
