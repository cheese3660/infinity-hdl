// Enter your pattern code here and click on the Play button
// below to execute your code. The results will then be visible
// in the Pattern Data view.
// 
// More information can be found in the documentation.
// 
// 
// Simple example:
// 
// import std.io;
// 
// struct Pattern {
//     u32 int;
//     float floating_point;
// };
// 
// Pattern my_pattern @ 0x00;
// std::print("0x{:08X}", my_pattern.int);

import std.io;

enum SaveType : u8 {
    Unknown = 0x00,
    World = 0x01,
    PartialWorld = 0x02
};

struct Version {
    s32 major;
    s32 minor;
    s32 revision;
    s32 patch;
} [[format("format_as_version")]]; 

struct String {
    s32 length;
    char data[length];
} [[format("format_as_string")]];

struct ModVersion {
    String id;
    Version version;    
};

struct ComponentMapping {
    u16 idx;
    String key;
};

fn format_as_fixed(s32 val) {
    double scaled = val / 1000.0;
    return std::format("{:.3f}", scaled);
};

using Fixed32 = s32 [[format("format_as_fixed")]];

struct Position {
    Fixed32 x;
    Fixed32 y; 
    Fixed32 z;
};

struct Quaternion {
    float w;
    float x;
    float y;
    float z;
};

using ComponentAddress = s32 [[format("format_as_caddr")]];


struct ComponentData {
    ComponentAddress this_address;
    ComponentAddress parent_address;
    u16 component_id [[format("format_as_component_type")]];
    Position position;
    Quaternion rotation;
    s32 input_count;
    s32 input_states[input_count];
    s32 output_count;
    s32 output_states[output_count];
    s32 custom_data_length;
    if (custom_data_length > 0)
    {
        u8 custom_data[custom_data_length];  
    }  
} [[name(lookup_component_name(this.component_id))]];

enum PegType : u8 {
    Undefined = 0x00,
    Input = 0x01,
    Output = 0x02
};

struct PegAddress {
    PegType peg_type;
    s32 component_address;
    s32 peg_index;
} [[format("format_as_paddr")]];


struct Wire {
    PegAddress start;
    PegAddress end;
    s32 circuit_state;
    float rotation;
} [[name(std::format("{} -> {}",format_as_paddr(this.start), format_as_paddr(this.end)))]];

struct LogicWorldSave {
    char header[16];
    u8 save_format;
    Version game_version;
    SaveType save_type;
    s32 component_count;
    s32 wire_count;
    s32 mod_count; 
    ModVersion mod_versions[mod_count];
    s32 component_id_count;
    ComponentMapping component_ids[component_id_count];
    ComponentData components[component_count];
    Wire wires[wire_count];
    
    s32 state_count;
    match (save_type) {
        (SaveType::World):
            u8 circuit_states[(state_count + 7) / 8];
        (SaveType::PartialWorld):
            s32 circuit_states[state_count];
    }
    char footer[16];
};



fn format_as_string(String val) {
    return std::format("{}",val.data);
};

fn format_as_paddr(PegAddress val)
{
    if (val.peg_type == PegType::Undefined) {
        return std::format("C-{}:U-{}", val.component_address, val.peg_index);
    } else if (val.peg_type == PegType::Input) {
        return std::format("C-{}:I-{}", val.component_address, val.peg_index);
    } else if (val.peg_type == PegType::Output) {
        return std::format("C-{}:O-{}", val.component_address, val.peg_index);
    }
};

fn format_as_caddr(s32 val) {
    return std::format("C-{}",val);
};

fn lookup_component_name(u16 id)
{
    for (u16 i = 0, i < parent.parent.component_id_count, i += 1) {
        if (parent.parent.component_ids[i].idx == id)
        {
            return std::format("{}",parent.parent.component_ids[i].key);
        }
    }
    return "<UNMAPPED COMPONENT>";
};

fn format_as_component_type(u16 id)
{
    for (u16 i = 0, i < save.component_id_count, i += 1) {
        if (save.component_ids[i].idx == id)
        {
            return std::format("{}",save.component_ids[i].key);
        }
    }
    return "<UNMAPPED COMPONENT>";
};

fn format_as_version(Version v)
{
    str major_component = std::format("{}", v.major);
    str minor_component = "";
    if (v.minor >= 0) {
        minor_component = std::format(".{}", v.minor);
    }
    str patch_component = "";
    if (v.patch >= 0) {
        patch_component = std::format(".{}", v.patch);
    }
    str revision_component = "";
    if (v.revision >= 0) {
        revision_component = std::format(".{}", v.revision);
    }
    return std::format("{}{}{}{}",major_component,minor_component,patch_component,revision_component);
};


LogicWorldSave save @ 0x0;