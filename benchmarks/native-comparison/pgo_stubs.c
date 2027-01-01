/* Link stubs for the instrumented PGO training worker only.
 *
 * The standalone Bun integration compiles Bun's Rust support crates without
 * WebKit, simdutf, Highway's compression kernels, or Bun's process bootstrap.
 * In every ordinary build that is invisible: nothing the six-engine worker
 * calls reaches those declarations, so fat LTO deletes the referencing code
 * before linking.
 *
 * `-Cprofile-generate` attaches a counter to each instrumented function and
 * keeps it alive, so the throwaway training binary suddenly needs the symbols
 * its dead code names.  These definitions satisfy the linker for that one
 * binary.  They are not linked into the measured worker: the final
 * `-Cprofile-use` build carries no instrumentation, so the same dead code is
 * removed again and the measured executable links exactly like the default
 * build.
 *
 * Every function stub aborts.  Reaching one would mean the worker executed
 * Bun code outside its Markdown engine, which must fail loudly rather than
 * quietly differ from the default build.
 *
 * macOS and Linux share one list.  ld64 strips more dead functions before it
 * resolves symbols than GNU ld does, so macOS needs fewer of these; the linker
 * drops the ones nothing names.
 */
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

#define FERROMARK_PGO_STUB(name) \
    void name(void); \
    void name(void) { abort(); }

FERROMARK_PGO_STUB(Bun__ANSI__next)
FERROMARK_PGO_STUB(Bun__collateUTF16)
FERROMARK_PGO_STUB(Bun__collateUTF8)
FERROMARK_PGO_STUB(Bun__isMark)
FERROMARK_PGO_STUB(Bun__isRightToLeftOrArabicNumber)
FERROMARK_PGO_STUB(Bun__linux_trace_emit)
FERROMARK_PGO_STUB(Bun__linux_trace_init)
FERROMARK_PGO_STUB(Bun__normalizeUTF16)
FERROMARK_PGO_STUB(Bun__parseDateTimeString)
FERROMARK_PGO_STUB(Bun__ramSize)
FERROMARK_PGO_STUB(Bun__ttySetMode)
FERROMARK_PGO_STUB(Bun__UIDNA__convert)
FERROMARK_PGO_STUB(Bun__UIDNA__open)
FERROMARK_PGO_STUB(Bun__UNormalizer2__isNormalized)
FERROMARK_PGO_STUB(Bun__UNormalizer2__uts46)
FERROMARK_PGO_STUB(Bun__visibleWidthExcludeANSI_latin1)
FERROMARK_PGO_STUB(Bun__visibleWidthExcludeANSI_utf16)
FERROMARK_PGO_STUB(Bun__visibleWidthExcludeANSI_utf8)
FERROMARK_PGO_STUB(Bun__visibleWidthExcludeANSI_utf8IndexAtWidth)
FERROMARK_PGO_STUB(Bun__WTFStringImpl__destroy)
FERROMARK_PGO_STUB(Bun__WTFStringImpl__ensureHash)
FERROMARK_PGO_STUB(bun_initialize_process)
FERROMARK_PGO_STUB(bun_remember_inherited_file_descriptors)
FERROMARK_PGO_STUB(bun_restore_stdio)
FERROMARK_PGO_STUB(BunString__createAtom)
FERROMARK_PGO_STUB(BunString__createExternalGloballyAllocatedLatin1)
FERROMARK_PGO_STUB(BunString__createExternalGloballyAllocatedUTF16)
FERROMARK_PGO_STUB(BunString__createStaticExternal)
FERROMARK_PGO_STUB(BunString__createStaticExternalLatin1WithHash)
FERROMARK_PGO_STUB(BunString__createStaticExternalUTF16WithHash)
FERROMARK_PGO_STUB(BunString__createSubstringSharingImpl)
FERROMARK_PGO_STUB(BunString__fromBytes)
FERROMARK_PGO_STUB(BunString__fromLatin1)
FERROMARK_PGO_STUB(BunString__fromLatin1Unitialized)
FERROMARK_PGO_STUB(BunString__fromUTF16)
FERROMARK_PGO_STUB(BunString__fromUTF16ToLatin1)
FERROMARK_PGO_STUB(BunString__fromUTF16Unitialized)
FERROMARK_PGO_STUB(BunString__makeThreadShareable)
FERROMARK_PGO_STUB(BunString__threadIsolatedCopy)
FERROMARK_PGO_STUB(BunString__tryCreateAtom)
FERROMARK_PGO_STUB(getPeakRSS)
FERROMARK_PGO_STUB(getRSS)
FERROMARK_PGO_STUB(highway_adler32)
FERROMARK_PGO_STUB(highway_brotli_quick_close)
FERROMARK_PGO_STUB(highway_brotli_quick_index)
FERROMARK_PGO_STUB(highway_brotli_quick_looks_binary)
FERROMARK_PGO_STUB(highway_brotli_quick_parse)
FERROMARK_PGO_STUB(highway_brotli_quick_write)
FERROMARK_PGO_STUB(highway_byte_set_prefix_length)
FERROMARK_PGO_STUB(highway_crc32)
FERROMARK_PGO_STUB(highway_deflate_count)
FERROMARK_PGO_STUB(highway_deflate_end_of_run)
FERROMARK_PGO_STUB(highway_deflate_make_codes)
FERROMARK_PGO_STUB(highway_deflate_start_block)
FERROMARK_PGO_STUB(highway_deflate_sum)
FERROMARK_PGO_STUB(highway_deflate_write)
FERROMARK_PGO_STUB(highway_zstd_assign_codes)
FERROMARK_PGO_STUB(highway_zstd_estimate_cost)
FERROMARK_PGO_STUB(highway_zstd_estimate_counts)
FERROMARK_PGO_STUB(highway_zstd_ladder_fill)
FERROMARK_PGO_STUB(highway_zstd_stages_index)
FERROMARK_PGO_STUB(highway_zstd_write_literals)
FERROMARK_PGO_STUB(is_executable_file)
FERROMARK_PGO_STUB(on_before_reload_process_posix)
FERROMARK_PGO_STUB(simdutf__base64_decode_from_binary)
FERROMARK_PGO_STUB(simdutf__base64_decode_from_binary_lenient)
FERROMARK_PGO_STUB(simdutf__base64_encode)
FERROMARK_PGO_STUB(simdutf__base64_length_from_binary)
FERROMARK_PGO_STUB(simdutf__convert_latin1_to_utf8)
FERROMARK_PGO_STUB(simdutf__convert_utf16le_to_utf8_with_errors)
FERROMARK_PGO_STUB(simdutf__convert_utf8_to_latin1_with_errors)
FERROMARK_PGO_STUB(simdutf__convert_utf8_to_utf16le_with_errors)
FERROMARK_PGO_STUB(simdutf__utf16_length_from_utf8)
FERROMARK_PGO_STUB(simdutf__utf8_length_from_latin1)
FERROMARK_PGO_STUB(simdutf__utf8_length_from_utf16le)
FERROMARK_PGO_STUB(simdutf__utf8_length_from_utf16le_with_replacement)
FERROMARK_PGO_STUB(simdutf__validate_ascii)
FERROMARK_PGO_STUB(simdutf__validate_ascii_with_errors)
FERROMARK_PGO_STUB(simdutf__validate_utf16le)
FERROMARK_PGO_STUB(simdutf__validate_utf8)
FERROMARK_PGO_STUB(simdutf__validate_utf8_with_errors)
FERROMARK_PGO_STUB(sys_preadv2)
FERROMARK_PGO_STUB(sys_pwritev2)
FERROMARK_PGO_STUB(URL__copy)
FERROMARK_PGO_STUB(URL__deinit)
FERROMARK_PGO_STUB(URL__encodedPassword)
FERROMARK_PGO_STUB(URL__encodedUsername)
FERROMARK_PGO_STUB(URL__fileSystemPath)
FERROMARK_PGO_STUB(URL__fragmentIdentifier)
FERROMARK_PGO_STUB(URL__fragmentIdentifierWithLeadingNumberSign)
FERROMARK_PGO_STUB(URL__fromString)
FERROMARK_PGO_STUB(URL__getFileURLString)
FERROMARK_PGO_STUB(URL__getHref)
FERROMARK_PGO_STUB(URL__getHrefJoin)
FERROMARK_PGO_STUB(URL__hasFragmentIdentifier)
FERROMARK_PGO_STUB(URL__hasOpaquePath)
FERROMARK_PGO_STUB(URL__hasSpecialScheme)
FERROMARK_PGO_STUB(URL__host)
FERROMARK_PGO_STUB(URL__hostname)
FERROMARK_PGO_STUB(URL__href)
FERROMARK_PGO_STUB(URL__isDefaultPort)
FERROMARK_PGO_STUB(URL__isValid)
FERROMARK_PGO_STUB(URL__password)
FERROMARK_PGO_STUB(URL__pathFromFileURL)
FERROMARK_PGO_STUB(URL__pathname)
FERROMARK_PGO_STUB(URL__port)
FERROMARK_PGO_STUB(URL__protocol)
FERROMARK_PGO_STUB(URL__protocolHostAndPort)
FERROMARK_PGO_STUB(URL__protocolIsInHTTPFamily)
FERROMARK_PGO_STUB(URL__query)
FERROMARK_PGO_STUB(URL__queryWithLeadingQuestionMark)
FERROMARK_PGO_STUB(URL__removeCredentials)
FERROMARK_PGO_STUB(URL__removeFragmentIdentifier)
FERROMARK_PGO_STUB(URL__removePort)
FERROMARK_PGO_STUB(URL__removeQuery)
FERROMARK_PGO_STUB(URL__setFragmentIdentifier)
FERROMARK_PGO_STUB(URL__setHost)
FERROMARK_PGO_STUB(URL__setHostAndPort)
FERROMARK_PGO_STUB(URL__setPassword)
FERROMARK_PGO_STUB(URL__setPathname)
FERROMARK_PGO_STUB(URL__setPort)
FERROMARK_PGO_STUB(URL__setProtocol)
FERROMARK_PGO_STUB(URL__setQuery)
FERROMARK_PGO_STUB(URL__setUsername)
FERROMARK_PGO_STUB(URL__string)
FERROMARK_PGO_STUB(URL__username)
FERROMARK_PGO_STUB(WTF__dtoa)
FERROMARK_PGO_STUB(WTF__numberOfProcessorCores)
FERROMARK_PGO_STUB(WTF__numberToExponential)
FERROMARK_PGO_STUB(WTF__numberToFixed)
FERROMARK_PGO_STUB(WTF__numberToPrecision)
FERROMARK_PGO_STUB(WTF__parseDate)
FERROMARK_PGO_STUB(WTF__parseDouble)
FERROMARK_PGO_STUB(WTFStringImpl__empty)
FERROMARK_PGO_STUB(WTFStringImpl__tryCopyToShare)
FERROMARK_PGO_STUB(WTFStringImpl__tryCreateUninitialized16)
FERROMARK_PGO_STUB(WTFStringImpl__tryCreateUninitialized8)

/* Bun names the hooks between its crates "<crate>.<function>", which C cannot
 * spell as an identifier.  macOS puts an underscore before every C symbol. */
#if defined(__APPLE__)
#define FERROMARK_PGO_SYMBOL(symbol) "_" symbol
#else
#define FERROMARK_PGO_SYMBOL(symbol) symbol
#endif
#define FERROMARK_PGO_HOOK_STUB(name, symbol) \
    void name(void) __asm__(FERROMARK_PGO_SYMBOL(symbol)); \
    void name(void) { abort(); }

FERROMARK_PGO_HOOK_STUB(bun_crash_handler_out_of_memory, "bun_alloc.__bun_crash_handler_out_of_memory")
FERROMARK_PGO_HOOK_STUB(bun_crash_handler_dump_stack_trace, "bun_core.__bun_crash_handler_dump_stack_trace")

/* The two data symbols.  Bun's C startup code records in the first which
 * standard streams are closed; zero means open, as for a worker started with
 * pipes.  The second is a buffer length of the zstd kernels left out above. */
int32_t bun_is_stdio_null[3];
const size_t highway_zstd_ladder_work_len = 0;
