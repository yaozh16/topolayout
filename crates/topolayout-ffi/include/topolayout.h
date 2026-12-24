/* Stable JSON ABI. All lengths count bytes, without a trailing NUL. */
#ifndef TOPOLAYOUT_H
#define TOPOLAYOUT_H
#include <stdint.h>
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif
#define TOPOLAYOUT_ABI_VERSION 1u
typedef struct { const uint8_t *data; size_t len; } topolayout_buffer;
enum { TOPOLAYOUT_OK=0, TOPOLAYOUT_BAD_ARGUMENT=1, TOPOLAYOUT_BAD_INPUT=2,
       TOPOLAYOUT_INTERNAL=3 };
uint32_t topolayout_abi_version(void);
/* out must be writable and empty, input must remain valid until return.
 * OK gives UTF-8 JSON, BAD_INPUT gives a UTF-8 diagnostic.
 * The caller must free either with the original loaded library. */
uint32_t topolayout_compute(const uint8_t *input, size_t len, topolayout_buffer *out);
/* Clears the buffer. Release all results before unloading the library. */
void topolayout_free(topolayout_buffer *out);
#ifdef __cplusplus
}
#endif
#endif
