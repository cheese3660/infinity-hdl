use ihdl_common::pretty::PrettyPrint;
use infinity_hdl::project::Project;

const SOURCE: &'static str = r#"
/*
    This is a test module meant specifically to test all possible operations on arrays that could
    lead to their reduction.

    We are not implementing port arrays yet, those will actually be compiler errors in this pass!
*/

module Test.NestedArraySlice;

port in Clock: bit;
port in Reset: bit;
port in WriteEn: bit;
port in RowSel: bit;
port in ColSel: bit;
port in WriteData: bit[7:0];
port out ReadData: bit[7:0];
port out PackedRow: bit[15:0];
port out RowsMatch: bit;
port out GridsDiffer: bit;
port out DiagMatch: bit;

NestedRegFile: process(Clock) {
    // 2x2 grid of 8-bit registers: outer len 2, inner len 2
    reg grid: [[bit[7:0]; 2]; 2];
    reg shadow: [[bit[7:0]; 2]; 2];

    // 1D combinational scratch array for slice assignments & reductions
    var row_buf: [bit[7:0]; 2];

    if (Reset) {
        for r in 0:1 {
            for c in 0:1 {
                grid[r][c] <- b'0000_0000';
                shadow[r][c] <- b'0000_0000';
            }
        }
    } else if (WriteEn) {
        match RowSel .. ColSel {
            b'00' => { grid[0][0] <- WriteData; }
            b'01' => { grid[0][1] <- WriteData; }
            b'10' => { grid[1][0] <- WriteData; }
            b'11' => { grid[1][1] <- WriteData; }
        }
        // Mirror row 0 into shadow row 1 so we have two grids to compare
        shadow[1][0:1] <- grid[0][0:1];
    }

    // 1. Sub-array extraction & array slice assignment
    if (RowSel) {
        row_buf[0:1] = grid[1][0:1];
    } else {
        row_buf[0:1] = grid[0][1:0];
    }

    // 2. Chained array index + vector bit-slice after splitting
    var out_byte = b'0000_0000';
    if (ColSel) {
        out_byte = row_buf[1][7:4] .. grid[1][0][3:0];
    } else {
        out_byte = row_buf[0];
    }

    // 3. Array equality / inequality reductions:
    //    (a) 1D sub-array == 1D scratch array (16-bit Equate)
    var rows_match = (grid[0] == row_buf);

    //    (b) Full 2D array != 2D array (32-bit NotEquate)
    var grids_differ = (grid != shadow);

    //    (c) Reversed slice == normal slice (16-bit Equate)
    var diag_match = (grid[0][0:1] == grid[1][1:0]);

    ReadData := out_byte;
    PackedRow := row_buf[1] .. row_buf[0];
    RowsMatch := rows_match;
    GridsDiffer := grids_differ;
    DiagMatch := diag_match;
}
"#;
fn main() {
    let mut project = Project::new();
    let res = project.ingest_builtin("Array.ihdl", SOURCE).unwrap();
    project.constant_fold_all();
    project.array_explode_all();
    project.vector_normalize_all();
    project.synthesize_all();
    println!("{}", res.borrow().render());
    // let export = project.export_all().unwrap();
    // export.dump_all();
}
