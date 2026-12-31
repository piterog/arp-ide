#ifndef JAMIRX_WESTON_GUARD_H
#define JAMIRX_WESTON_GUARD_H

#include <stdint.h>

/* Synthetic model only. No value returned here authorizes real input or capture.
 * The caller supplies all identities and observations; none are authenticated.
 * This API is neither thread-safe nor atomic with compositor event delivery. */
typedef struct {
    uint64_t run;
    uint64_t client;
    uint64_t surface;
    uint64_t surface_cycle;
    uint64_t seat;
} jx_guard_identity;

typedef enum {
    JX_GUARD_POINTER = 1,
    JX_GUARD_KEYBOARD = 2,
    JX_GUARD_CAPTURE = 3
} jx_guard_event;

typedef enum {
    JX_GUARD_DENIED = 0,
    JX_GUARD_SYNTHETIC_MATCH = 1
} jx_guard_result;

/* Private by convention: initialize via jx_guard_init; do not mutate fields.
 * Each instance is confined to one caller, with no concurrent access. */
typedef struct {
    jx_guard_identity expected;
    uint64_t sequence;
    unsigned int event_mask;
    unsigned int active;
    unsigned int observed_event;
    uint64_t focus_generation;
} jx_guard;

/* mask bits are (1u << JX_GUARD_POINTER), KEYBOARD and CAPTURE. Zero,
 * unknown bits or zero identity components create a permanently denied state.
 * Calling init again resets the instance; the caller must use a fresh
 * identity for each synthetic run. This model cannot enforce uniqueness. */
jx_guard_result jx_guard_init(jx_guard *guard, jx_guard_identity expected,
                              unsigned int event_mask);

/* Every observation and decision must use consecutive sequence numbers,
 * starting at 1. A mismatched identity, event, or focus invalidates the run.
 * focused must be exactly 1; the caller supplies this unverified signal.
 * A successful observation can be consumed by exactly one matching decision.
 * Both calls require focused == 1 and the same nonzero focus_generation.
 * The generation is supplied by the caller, is unauthenticated and can omit
 * changes; matching signals do not establish real atomicity. */
jx_guard_result jx_guard_observe(jx_guard *guard, uint64_t sequence,
                                 jx_guard_identity observed,
                                 jx_guard_event event, int focused,
                                 uint64_t focus_generation);
jx_guard_result jx_guard_decide(jx_guard *guard, uint64_t sequence,
                                jx_guard_identity observed,
                                jx_guard_event event, int focused,
                                uint64_t focus_generation);

/* Deny the current synthetic run until reinitialized. Safe with NULL. */
void jx_guard_cancel(jx_guard *guard);

#endif
