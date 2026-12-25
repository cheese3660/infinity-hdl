use infinity_hdl::project::Project;

pub const SOURCE: &'static str = r#"
module Symphony.RegisterFile;


port in Clock: bit;
port in Reset: bit;
port in Write: bit;

port in RegA: bit[3:0];
port in RegB: bit[3:0];
port in RegW: bit[3:0];

port in DIn: bit[31:0];

port out AOut: bit[31:0];
port out BOut: bit[31:0];

REGISTERS: process(Clock)
{
    reg RegFile: [bit[31:0]; 15]; // We have 15 general purpose registers
    if (Reset) {
        for i in 0:14 {
            RegFile[i] <- x'0000_0000';
        }
    } else if (Write) {
        // TBH We do in the standard library need something for this
        match RegW {
            x'0' => {}
            x'1' => {
                RegFile[0] <- DIn;
            }
            x'2' => {
                RegFile[1] <- DIn;
            }
            x'3' => {
                RegFile[2] <- DIn;
            }
            x'4' => {
                RegFile[3] <- DIn;
            }
            x'5' => {
                RegFile[4] <- DIn;
            }
            x'6' => {
                RegFile[5] <- DIn;
            }
            x'7' => {
                RegFile[6] <- DIn;
            }
            x'8' => {
                RegFile[7] <- DIn;
            }
            x'9' => {
                RegFile[8] <- DIn;
            }
            x'A' => {
                RegFile[9] <- DIn;
            }
            x'B' => {
                RegFile[10] <- DIn;
            }
            x'C' => {
                RegFile[11] <- DIn;
            }
            x'D' => {
                RegFile[12] <- DIn;
            }
            x'E' => {
                RegFile[13] <- DIn;
            }
            x'F' => {
                RegFile[14] <- DIn;
            }
        }
    }
    var A: bit[31:0];
    var B: bit[31:0];
    match RegA {
        x'0' => {}
        x'1' => {
            A = RegFile[0];
        }
        x'2' => {
            A = RegFile[1];
        }
        x'3' => {
            A = RegFile[2];
        }
        x'4' => {
            A = RegFile[3];
        }
        x'5' => {
            A = RegFile[4];
        }
        x'6' => {
            A = RegFile[5];
        }
        x'7' => {
            A = RegFile[6];
        }
        x'8' => {
            A = RegFile[7];
        }
        x'9' => {
            A = RegFile[8];
        }
        x'A' => {
            A = RegFile[9];
        }
        x'B' => {
            A = RegFile[10];
        }
        x'C' => {
            A = RegFile[11];
        }
        x'D' => {
            A = RegFile[12];
        }
        x'E' => {
            A = RegFile[13];
        }
        x'F' => {
            A = RegFile[14];
        }
    }
    match RegB {
        x'0' => {}
        x'1' => {
            B = RegFile[0];
        }
        x'2' => {
            B = RegFile[1];
        }
        x'3' => {
            B = RegFile[2];
        }
        x'4' => {
            B = RegFile[3];
        }
        x'5' => {
            B = RegFile[4];
        }
        x'6' => {
            B = RegFile[5];
        }
        x'7' => {
            B = RegFile[6];
        }
        x'8' => {
            B = RegFile[7];
        }
        x'9' => {
            B = RegFile[8];
        }
        x'A' => {
            B = RegFile[9];
        }
        x'B' => {
            B = RegFile[10];
        }
        x'C' => {
            B = RegFile[11];
        }
        x'D' => {
            B = RegFile[12];
        }
        x'E' => {
            B = RegFile[13];
        }
        x'F' => {
            B = RegFile[14];
        }
    }
    AOut := A;
    BOut := B;
}
"#;
fn main() {
    let mut project = Project::new();
    let res = project.ingest_builtin("RegisterFile.ihdl", SOURCE).unwrap();
    project.constant_fold_all();
    project.constant_fold_all();
    project.array_explode_all();
    project.vector_normalize_all();
    project.synthesize_all();
    let export = project.export_all().unwrap();
    export.dump_all();
}
