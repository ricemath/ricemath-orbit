Not caught before this row: 4; killed by this row: 4; listed as equivalent: 0.

| Location | Mutation | Killed by |
|---|---|---|
| `branch` (capi/src/lib.rs line 688) | body replaced with `Ok(false)` / `Ok(true)` | `branch_zero_and_one_match_core`, `branch_out_of_range_is_invalid_input` |
| `branch` line 689 | delete match arm 0 | `branch_out_of_range_is_invalid_input`, `branch_zero_and_one_match_core` (code 0 must succeed) |
| `branch` line 690 | delete match arm 1 | `branch_zero_and_one_match_core` (code 1 must match the core right branch) |

Timeout: `copy_text` line 122, `-=` to `/=`. The loop `while !text.is_char_boundary(length)` stops
in the real code because `length` falls by 1 each pass and index 0 is always a boundary. With `/=`,
`length` does not change (divided by 1), so the loop never ends if the cut falls inside a multibyte
character. The loop has no other limit. The text given to `copy_text` is a fixed ASCII string from
the code (field and reason names), so the loop body does not run today. Code is not changed in this row;
the location to review is capi/src/lib.rs `copy_text`, the `while` loop at line 121.
