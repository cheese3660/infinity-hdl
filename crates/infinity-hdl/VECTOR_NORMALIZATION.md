Vector Normalization - This is where we finally normalize vectors such that they always go down to 0
Including in ports (however in port normalization means basically nothing)

Examples

```
signal x: bit[0:7]; // This needs to get normalized to signal x: bit[7:0];

// But when someone does
// x[7] that needs to become x[0]
// and when someone does
// x[0:7] that needs to become x[7:0], but x[7:0] becomes x[0:7] which needs to become x[0] .. x[1] .. x[2] .. x[3] .. x[4] .. x[5] .. x[6] .. x[7] (in the next step of the vector normalization pipeline)

```

So that means there are 2 steps - the normalization of declarations and their dependent sub vectors

Then the normalization of reversed ranges to concatenation