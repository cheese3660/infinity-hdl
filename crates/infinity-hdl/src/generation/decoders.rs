// This specifically is meant to solve decoder generation
// What is the purpose of a decoder, to take a value and see if it matches given bit-strings, and
// say which one it does Example for a 3 bit decoder
// '000' => Out[0]
// '001' => Out[1]
// '010' => Out[2]
// '011' => Out[3]
// '100' => Out[4]
// '101' => Out[5]
// '110' => Out[6]
// '111' => Out[7]
//
// But there are other ways this could be used for example -- some of the given states could be
// dropped Or we could have don't-cares in the selection, so we could have with a 1 hot state
// machine with 8 states instead
//
// 'xxxxxxx1' => Out[0]
// 'xxxxxx1x' => Out[1]
// 'xxxxx1xx' => Out[2]
// 'xxxx1xxx' => Out[3]
// 'xxx1xxxx' => Out[4]
// 'xx1xxxxx' => Out[5]
// 'x1xxxxxx' => Out[6]
// '1xxxxxxx' => Out[7]
//
// Or it could somehow be a combination of the 2, which is why we need to look in columns for mutual
//
// The simplest thing would be to allow multiple matches ... however I don't think that's the best
// We might want to ensure that for such a thing, that this acts like a priority encoder
// Meaning that a match on one row would basically act like an assertion that the value in the
// columns Is the opposite in the following rows if everything else would otherwise match
// This is going to be a really fun problem, but this is the core of RTL synthesis, and not having
// Something like this would be ... hell :3
//
// And then generally we should ensure all arms take the same amount of time to decode
//
// Though ... we can add an option to ignore mutual exclusivity -- what would that look like syntax
// wise?
//
//
//
//
use crate::{comptime_elaborate::Project, generation::Generator, module::GeneratedModule};
use ihdl_common::{add, ast::ModDecData, connection, entity};
use smallvec::{SmallVec, smallvec};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum DefaultType {
    #[default]
    NoDefault, /* I.E. all cases are handled -- or a default is determined explicitly or
                * implicitly not to be needed */
    NandDefault /* This choice will add an extra tick of delay to the decoder ... we can do
                 * better Defaults eventually */
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct DecoderReport {
    pub true_codes: Vec<Vec<ihdl_common::BitString>>,
    pub default_type: DefaultType,
    pub width: u16
}

impl DecoderReport {
    // INVARIANT: This gets called in order from the highest to least priority before this
    // Otherwise something like:
    // 'xxx1'
    // 'xx1x'
    // 'x1xx'
    //
    // In the order of 2 then 1 before 3, would cause the followint
    // 'x101' as 2 would have been encoded as 'xx10' prior, so we need to cancel out the very first
    // one
    fn find_conflicting_bits(
        to_update: &ihdl_common::BitString,
        set_in_stone: &ihdl_common::BitString
    ) -> Option<SmallVec<[(u16, bool); 4]>> {
        // This returns what bits should be updated in the bitstring should the two strings match
        assert_eq!(to_update.len(), set_in_stone.len());
        let mut result = SmallVec::new();
        for i in 0..to_update.len() {
            if set_in_stone.dont_care[i] {
                // We can't update anything here, so we just skip it
                continue;
            }
            if to_update.dont_care[i] {
                result.push((i as u16, set_in_stone.bits[i]));
                continue;
            }
            // These can't physically overlap at all, so we don't actually encode it with priority
            // at all
            if to_update.bits[i] != set_in_stone.bits[i] {
                return None;
            }
        }
        Some(result)
    }

    fn priority_encode(
        bs: ihdl_common::BitString,
        priors: &[ihdl_common::BitString]
    ) -> SmallVec<[ihdl_common::BitString; 4]> {
        // The goal of this is to make the bitstring such that it excludes any of the priors that
        // would match with it
        let mut result_vec = smallvec![bs];

        for prior in priors {
            let mut next_vec = smallvec![];

            for cur in result_vec {
                let conflicting = Self::find_conflicting_bits(&cur, prior);
                match conflicting {
                    Some(v) => {
                        if v.len() == 0 {
                            // We drop this
                            continue;
                        } else {
                            // We have to find all the distinct patterns of these bits that would
                            // not match, we have a pattern of all the conflicts here
                            // binary counting should help us here?
                            //
                            // We can do this much easier with a splitting algorithm that emits
                            // "sub-cubes" rather than minterms
                            // so something like `1111` and `xxxx` becomes
                            // `0xxx`
                            // `10xx`
                            // `110x`
                            // `1110`
                            // rather than
                            // `0001`
                            // `0010`
                            // `0011`
                            // `....` counting up to `1110`
                            for split in 0..v.len() {
                                // let mut copy = SmallVec::with_capacity(v.len());
                                // We should go from 1 to 2^n, flipping bits like it is binary
                                let mut cur_copy = cur.clone();
                                for j in 0..=split {
                                    let (cur_idx, prior_val) = v[j];
                                    let val = if j == split { !prior_val } else { prior_val };
                                    // SAFETY: find_conflicting bits can only return a value in the
                                    // range of 0..len & it asserts an invariant of both having the
                                    // same length
                                    unsafe {
                                        cur_copy.bits.set_unchecked(cur_idx as usize, val);
                                        cur_copy.dont_care.set_unchecked(cur_idx as usize, false);
                                    }
                                }
                                next_vec.push(cur_copy);
                            }
                        }
                    }
                    None => {
                        next_vec.push(cur);
                    }
                }
            }
            result_vec = next_vec;
            if result_vec.len() == 0 {
                break;
            }
        }
        result_vec
    }

    pub fn make_report(
        bit_count: u16,
        wanted_states: Vec<Vec<ihdl_common::BitString>>,
        parallel: bool,
        need_default: bool
    ) -> DecoderReport {
        let mut wanted_flat_vector = Vec::new();
        let mut lengths = Vec::new();

        if !parallel {
            for state in wanted_states {
                // let mut to_extend = Vec::new();
                let mut state_length = 0;
                for substate in state {
                    let res = Self::priority_encode(substate, wanted_flat_vector.as_slice());
                    state_length += res.len();
                    wanted_flat_vector.extend(res);
                }
                lengths.push(state_length);
            }
        } else {
            lengths = wanted_states.iter().map(|x| x.len()).collect();
            wanted_flat_vector = wanted_states.into_iter().flatten().collect();
        }

        // We just want to make this assertion here even though if we don't go through the parallel
        // path it just makes sense
        for v in wanted_flat_vector.iter() {
            assert_eq!(v.len(), bit_count as usize);
        }

        let default_mode = if need_default {
            let fake_bs = ihdl_common::BitString::dont_care(bit_count as usize);
            let prio = Self::priority_encode(fake_bs, wanted_flat_vector.as_slice());
            if prio.is_empty() {
                DefaultType::NoDefault
            } else {
                DefaultType::NandDefault
            }
        } else {
            DefaultType::NoDefault
        };

        let mut iter = wanted_flat_vector.into_iter();
        DecoderReport {
            true_codes: lengths
                .iter()
                .map(|&len| iter.by_ref().take(len).collect())
                .collect(),
            default_type: default_mode,
            width: bit_count
        }
    }

    pub fn is_one_hot(&self) -> bool {
        // Basically if every single case is such that it has one single non don't care 1 or 0
        // Then this is a one hot decoder and can be vastly simplified
        self.true_codes.iter().all(|x| {
            x.iter()
                .all(|y| y.dont_care.iter().filter(|x| *x).count() == y.len() - 1)
        })
    }
}

#[derive(Default, Debug, Clone)]
pub struct DecoderGenerator {
    pub next: usize
}

// TODO: Mega decoder optimizations at some point
impl Generator for DecoderGenerator {
    type Args = DecoderReport;

    fn generate(&mut self, report: Self::Args, project: &mut Project) -> GeneratedModule {
        let name = project.intern(&format!(
            "__Generated.Decoder.Decoder{}Id{}",
            report.width, self.next
        ));
        let mut module = ModDecData::new(name);
        self.next += 1;

        let needs_default = report.default_type != DefaultType::NoDefault;
        let one_hot = report.is_one_hot();

        // Let's set up all the ports for the decoder
        add!((module, project):
            import("MHG.Buffer" as Buffer);
            import("MHG.Inverter" as Inverter);
            port(in Select: report.width);
            repeat i (report.true_codes.len()) times {
                #[multinet]
                port(out("Case{i}") : 1);
            }
            if (needs_default) {
                #[multinet]
                port(out Default : 1);
                signal(PreOut : report.true_codes.len() as u16);
                signal(NandDefault : 1);
                repeat i (report.true_codes.len()) times {
                    let case_sig = intern(format!("Case{i}").as_str());
                    entity(("OutBuf{i}"): Buffer(
                        In = PreOut[i],
                        Out = (case_sig)
                    ));
                }
                entity(("DefaultInv"): Inverter(
                    In = NandDefault,
                    Out = Default
                ))
            }
            if (one_hot) {
                repeat i (report.true_codes.len()) times {
                    let case = &report.true_codes[i];
                    let case_sig = intern(format!("Case{i}").as_str());
                    repeat j (case.len()) times {
                        let bitstring = &case[j];
                        let idx = bitstring.dont_care.iter().position(|x| !x).unwrap();
                        let bit = bitstring.bits[idx];
                        if (needs_default)
                        {
                            if (bit) {
                                entity(("CaseInBuf{i}_{j}"): Buffer(
                                    In = Select[idx],
                                    Out => PreOut[i],
                                    Out => NandDefault,
                                ));
                            } else {
                                entity(("CaseInInv{i}_{j}"): Inverter(
                                    In = Select[idx],
                                    Out => PreOut[i],
                                    Out => NandDefault,
                                ))
                            }
                        } else {
                            if (bit) {
                                entity(("CaseInBuf{i}_{j}"): Buffer(
                                    In = Select[idx],
                                    Out = (&case_sig)
                                ));
                            } else {
                                entity(("CaseInInv{i}_{j}"): Inverter(
                                    In = Select[idx],
                                    Out = (&case_sig)
                                ))
                            }
                        }
                    }
                }
            } else {
                // Now this is going to be your pretty standard decoder construction
                // let flattened_cases = report.true_codes.iter().flatten().collect::<Vec<_>>();

                repeat i (report.true_codes.len()) times {
                    let case_sig = intern(format!("Case{i}").as_str());
                    let case = &report.true_codes[i];
                    repeat j (case.len()) times {
                        signal(("Case{i}_{j}_In") : 1);
                        let sig_name = intern(format!("Case{i}_{j}_In").as_str());
                        if (needs_default)
                        {
                            entity(("Inv{i}_{j}"): Inverter(
                                In = (sig_name),
                                Out => PreOut[i],
                                Out => NandDefault,
                            ));
                        } else {
                            entity(("Inv{i}_{j}"): Inverter(
                                In = (sig_name),
                                Out = (&case_sig)
                            ));
                        }
                    }
                }
            }
        );
        if !one_hot {
            for b in 0..report.width {
                let relevant_cases = report
                    .true_codes
                    .iter()
                    .enumerate()
                    .map(|(case, x)| {
                        (
                            case,
                            x.iter()
                                .enumerate()
                                .filter(|(subcase, y)| !y.dont_care[b as usize])
                                .map(|(x, y)| (x, y.bits[b as usize]))
                                .collect::<Vec<_>>()
                        )
                    })
                    .collect::<Vec<_>>();
                // This is where we have to do a bunch of bullshit
                let mut pos_cases = Vec::new();
                let mut neg_cases = Vec::new();

                for &(case, ref subcases) in &relevant_cases {
                    let mut pos = Vec::new();
                    let mut neg = Vec::new();
                    for &(subcase, value) in subcases {
                        if value {
                            pos.push(subcase);
                        } else {
                            neg.push(subcase);
                        }
                    }
                    if !pos.is_empty() {
                        pos_cases.push((case, pos));
                    }
                    if !neg.is_empty() {
                        neg_cases.push((case, neg));
                    }
                }

                if !pos_cases.is_empty() {
                    let mut case_entity = entity!(project; ("CaseInv{b}"): Inverter(
                        In = Select[b]
                    ));
                    for (case, subcases) in pos_cases {
                        for subcase in subcases {
                            let sig_name =
                                project.intern(format!("Case{case}_{subcase}_In").as_str());
                            case_entity.add_connection(connection!(project; Out => (sig_name)))
                        }
                    }
                    module.add(case_entity);
                }
                if !neg_cases.is_empty() {
                    let mut case_entity = entity!(project; ("CaseBuf{b}"): Buffer(
                        In = Select[b]
                    ));
                    for (case, subcases) in neg_cases {
                        for subcase in subcases {
                            let sig_name =
                                project.intern(format!("Case{case}_{subcase}_In").as_str());
                            case_entity.add_connection(connection!(project; Out => (sig_name)))
                        }
                    }
                    module.add(case_entity);
                }
            }
        }
        GeneratedModule {
            generated_definition: Box::new(module.into())
        }
    }
}
