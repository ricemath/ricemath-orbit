/* Optional uncertainty interface of ricemath-orbit. Hand written; the plain header is not changed.
 *
 * Frozen layouts (each type has its own guard, equal in every ricemath library, so headers of
 * several libraries can be included in any order):
 *   rm_measured         { double value, std_dev; }                 16 bytes, offsets 0, 8
 *   rm_measured_out     { double value, std_dev; int32_t note; }   24 bytes, offsets 0, 8, 16
 *   rm_measured_f32     { float value, std_dev; }                  8 bytes, offsets 0, 4
 *   rm_measured_out_f32 { float value, std_dev; int32_t note; }    12 bytes, offsets 0, 4, 8
 *
 * Notes: 0 is nothing to report. Else note = kind + 256 * (input position + 1), with positions
 * counted from zero. Kind 1 is near_limit; kind 2 is unavailable (value and std_dev are NaN).
 * A kind alone (no position) is a seam with no named input. A call with a note returns status 0.
 * Read a note: kind = note % 256; position = note / 256 - 1 when note >= 256.
 * rm_orbit_note_text(note) returns a static NUL-terminated text; never free it.
 */
#ifndef RICEMATH_ORBIT_UNCERTAIN_H
#define RICEMATH_ORBIT_UNCERTAIN_H
#include <stdint.h>
#include "ricemath_orbit.h"
#ifdef __cplusplus
extern "C" {
#endif
#define RM_ORBIT_NOTE_NONE 0 /* Nothing to report. */
#define RM_ORBIT_NOTE_NEAR_LIMIT 1 /* Kind: the input is near a limit. */
#define RM_ORBIT_NOTE_UNAVAILABLE 2 /* Kind: no uncertainty value; value and std_dev are NaN. */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
#endif
#ifndef RM_MEASURED_OUT_F32_DEFINED
#define RM_MEASURED_OUT_F32_DEFINED
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
/* Static text of a note: "none", "near_limit", "unavailable" or "unknown". */
const char *rm_orbit_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
