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

#[derive(Clone, Debug)]
pub struct Input {
    pub name: String,
    pub source: Source,
    pub fit: Fit,
    pub size: Option<(u32, u32)>,
}
#[derive(Clone, Debug)]
pub struct Effect {
    pub shader: PathBuf,
    pub inputs: Vec<Input>,
    pub values: Vec<(&'static str, Value)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drawn {
    pub shader: PathBuf,
    // NOTE: A texture's number stays when a video goes on; the frame's doesn't.
    pub textures: Vec<(String, Texture, u64)>,
    pub values: Vec<(&'static str, Value)>,
}

// NOTE: Shaders are written in Qt's GLSL and turned into OpenGL ES here.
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
