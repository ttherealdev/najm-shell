//! Pictures that a shader makes out of others: the wallpaper's transitions. The shader files are the ones Qt uses;
//! they are read and compiled when they are first wanted.

use crate::images::{Fit, Source};
use crate::paint::Texture;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(f32),
    Whole(i32),
    Two([f32; 2]),
    Three([f32; 3]),
    Four([f32; 4]),
}

/// What goes into a shader
#[derive(Clone, Debug)]
pub struct Input {
    pub name: String,
    pub source: Source,
    pub fit: Fit,
    /// In pixels; nothing is as big as the effect
    pub size: Option<(u32, u32)>,
}
#[derive(Clone, Debug)]
pub struct Effect {
    pub shader: PathBuf,
    pub inputs: Vec<Input>,
    pub values: Vec<(&'static str, Value)>,
}

/// The same with its pictures loaded, ready to be drawn
#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub shader: PathBuf,
    /// A texture's number stays when a video goes on; the frame's doesn't
    pub textures: Vec<(String, Texture, u64)>,
    pub values: Vec<(&'static str, Value)>,
}

/// Qt's GLSL as OpenGL ES has it: a uniform for each member of the block, and samplers without fixed places
pub fn for_es(source: &str) -> String {
    let mut out = String::from("#version 310 es\nprecision highp float;\nprecision highp int;\nprecision highp sampler2D;\n");
    let mut block = false;
    for line in source.lines() {
        let l = line.trim();
        if l.starts_with("#version") {
            continue;
        }
        if l.starts_with("layout(std140") {
            block = true;
            continue;
        }
        if block {
            match l {
                "};" | "}" => block = false,
                "" | "{" => {}
                member => {
                    out.push_str("uniform ");
                    out.push_str(member);
                }
            }
        } else if let Some((_, rest)) = l.split_once(") uniform sampler2D ").filter(|_| l.starts_with("layout(binding")) {
            out.push_str("uniform sampler2D ");
            out.push_str(rest);
        } else {
            out.push_str(line);
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unpacks_the_block() {
        let qt = "#version 440\nlayout(location = 0) in vec2 qt_TexCoord0;\nlayout(std140, binding = 0) uniform buf {\n    mat4 qt_Matrix;\n    float u_progress;\n};\nlayout(binding = 1) uniform sampler2D u_tex_old;\nvoid main() { }\n";
        let es = for_es(qt);
        let after = es.split_once("sampler2D;\n").unwrap().1;
        assert_eq!(after, "layout(location = 0) in vec2 qt_TexCoord0;\nuniform mat4 qt_Matrix;\nuniform float u_progress;\n\nuniform sampler2D u_tex_old;\nvoid main() { }\n");
    }
}
