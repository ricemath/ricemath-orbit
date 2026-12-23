/* Probe: second library header with the same guarded types, layouts, notes. */
#include <stddef.h>
#include <string.h>
#include "ricemath_orbit_uncertain.h"
/* A second library header with the same guarded types, included after ours. */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
#endif
#ifndef RM_MEASURED_OUT_DEFINED
#define RM_MEASURED_OUT_DEFINED
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#include "ricemath_orbit_uncertain.h"
int main(void) {
    rm_measured_out o = {1.0, 2.0, 0};
    rm_measured m = {o.value, o.std_dev};
    rm_measured_f32 f = {1.0f, 2.0f};
    rm_measured_out_f32 of = {f.value, f.std_dev, 0};
    if (sizeof m != 16 || sizeof o != 24 || sizeof f != 8 || sizeof of != 12) return 1;
    if (offsetof(rm_measured, std_dev) != 8 || offsetof(rm_measured_out, note) != 16) return 2;
    if (offsetof(rm_measured_f32, std_dev) != 4 || offsetof(rm_measured_out_f32, note) != 8) return 3;
    if (strcmp(rm_orbit_note_text(0), "none") != 0) return 4;
    for (int32_t pos = 0; pos < 4; pos++) {
        if (strcmp(rm_orbit_note_text(1 + 256 * (pos + 1)), "near_limit") != 0) return 5;
        if (strcmp(rm_orbit_note_text(2 + 256 * (pos + 1)), "unavailable") != 0) return 6;
    }
    if (rm_orbit_note_text(1) != rm_orbit_note_text(1 + 256)) return 7;
    return of.note;
}
