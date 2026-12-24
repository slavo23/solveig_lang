#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &[u8]| {
    solveig_fuzz::bytecode::exercise_structured(input);
});
