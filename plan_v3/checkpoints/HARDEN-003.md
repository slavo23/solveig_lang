# HARDEN-003 checkpoint

Implementation has not started. A spawned `readLine` child keeps the process
alive until its input closes even after main returns. Normal `Finished` does
not run sibling shutdown, and scoped blocking workers must join. Begin by
writing the complete per-request shutdown table before changing worker topology.
