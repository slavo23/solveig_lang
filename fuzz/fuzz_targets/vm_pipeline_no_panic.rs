#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: solveig_fuzz::pipeline::VmInput| {
    solveig_fuzz::pipeline::exercise(&input);
});
