#include <assert.h>
#include "sched_policy.h"
/* Additional cross-check of the separate pure thread JOIN policy.
 * This is NOT process WAIT and does not exercise a running scheduler. */
void rules(uint64_t end) {
    assert(end > 0 && end < UINT64_MAX);
    assert(os_join_step_v1(end, end-1, JOIN_LIVE) == JOIN_WAIT);
    assert(os_join_step_v1(end, end-1, JOIN_DEPARTING) == JOIN_CLAIM);
    for (unsigned i=0; i<=1; ++i) {
        assert(os_join_step_v1(end, end+i, JOIN_LIVE) == JOIN_EXPIRE);
        assert(os_join_step_v1(end, end+i, JOIN_DEPARTING) == JOIN_EXPIRE);
        assert(os_join_step_v1(end, end+i, JOIN_ALREADY_EXITED) == JOIN_CLAIM);
    }
    assert(os_join_step_v1(UINT64_MAX, UINT64_MAX, JOIN_LIVE) == JOIN_WAIT);
}
