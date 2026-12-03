//! Reading a game log and saying what probably went wrong, in plain words.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrashKind {
    OutOfMemory,
    WrongJava,
    MissingModDependency,
    DuplicateMod,
    GraphicsDriver,
    ShaderFailure,
    JvmCrash,
    MixinFailure,
    WrongGameVersion,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashHint {
    pub kind: CrashKind,
    pub title: String,
    pub advice: String,
}

fn java_for_class_version(major: u32) -> Option<u32> {
    // Class file major 52 is Java 8, and each release adds one.
    major.checked_sub(44).filter(|j| *j >= 8)
}

fn class_version(log: &str) -> Option<u32> {
    let i = log.find("class file version ")?;
    let rest = &log[i + "class file version ".len()..];
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

pub fn analyze(log: &str) -> Vec<CrashHint> {
    let mut out = Vec::new();
    let has = |s: &str| log.contains(s);
    if has("java.lang.OutOfMemoryError")
        || has("There is insufficient memory for the Java Runtime Environment")
    {
        out.push(CrashHint {
            kind: CrashKind::OutOfMemory,
            title: "The game ran out of memory".into(),
            advice: "Raise the maximum memory for this instance, or remove heavy mods. Keep it below your free system RAM.".into(),
        });
    }
    if has("UnsupportedClassVersionError") || has("more recent version of the Java Runtime") {
        let advice = match class_version(log).and_then(java_for_class_version) {
            Some(j) => format!("Something in this instance needs Java {j} or newer. Pick a newer Java for the instance in its settings."),
            None => "Something in this instance needs a newer Java than the one selected. Pick a newer Java in the instance settings.".into(),
        };
        out.push(CrashHint {
            kind: CrashKind::WrongJava,
            title: "Wrong Java version".into(),
            advice,
        });
    }
    if has("Missing or unsupported mandatory dependencies")
        || has("Incompatible mods found")
        || has("Mod resolution failed")
        || has("requires any version of")
        || has("Could not find required mod")
        || has("Unmet dependency")
    {
        out.push(CrashHint {
            kind: CrashKind::MissingModDependency,
            title: "A mod is missing something it needs".into(),
            advice: "Read the mod loader's message above this line. Install the mod or library it names, or the right version of it, or remove the mod that asks for it.".into(),
        });
    }
    if has("Duplicate mod") || has("Found duplicate mods") || has("duplicate mod") {
        out.push(CrashHint {
            kind: CrashKind::DuplicateMod,
            title: "The same mod is installed twice".into(),
            advice: "Open the mods list, find the two copies and delete or disable the older one."
                .into(),
        });
    }
    if has("GLFW error 65542")
        || has("WGL: The driver does not appear to support OpenGL")
        || has("Pixel format not accelerated")
        || has("failed to create window")
    {
        out.push(CrashHint {
            kind: CrashKind::GraphicsDriver,
            title: "The graphics driver would not open a window".into(),
            advice: "Update your graphics driver. On a laptop with two GPUs, run the launcher on the faster one.".into(),
        });
    }
    if (has("shader") || has("Shader"))
        && (has("Failed to compile") || has("compile error") || has("Shader compilation failed"))
    {
        out.push(CrashHint {
            kind: CrashKind::ShaderFailure,
            title: "A shader pack failed to compile".into(),
            advice: "Turn off the shader pack, or switch to a pack that matches your Minecraft version and graphics card.".into(),
        });
    }
    if has("MixinApplyError")
        || has("Mixin apply failed")
        || has("InvalidMixinException")
        || has("Mixin transformation of")
        || has("Critical injection failure")
    {
        out.push(CrashHint {
            kind: CrashKind::MixinFailure,
            title: "A mod failed to patch the game".into(),
            advice: "Two mods may clash, or one was built for a different Minecraft or loader version. The mod named next to the Mixin error is the first one to update or remove.".into(),
        });
    }
    if has("is not compatible with Minecraft")
        || has("requires version") && has("of minecraft")
        || has("Mod requires minecraft")
        || has("Unsupported Minecraft version")
    {
        out.push(CrashHint {
            kind: CrashKind::WrongGameVersion,
            title: "A mod is built for another Minecraft version".into(),
            advice: "Get the build of that mod that matches this instance's Minecraft version, or remove it.".into(),
        });
    }
    if has("hs_err_pid") || has("A fatal error has been detected by the Java Runtime Environment") {
        out.push(CrashHint {
            kind: CrashKind::JvmCrash,
            title: "The Java runtime itself crashed".into(),
            advice: "Try another Java build from Settings, drop custom JVM flags, and update graphics drivers. The hs_err file in the game folder has the details.".into(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(log: &str) -> Vec<CrashKind> {
        analyze(log).into_iter().map(|h| h.kind).collect()
    }

    #[test]
    fn out_of_memory() {
        assert_eq!(
            kinds("Exception in thread \"main\" java.lang.OutOfMemoryError: Java heap space"),
            vec![CrashKind::OutOfMemory]
        );
    }

    #[test]
    fn wrong_java_names_the_needed_version() {
        let log = "java.lang.UnsupportedClassVersionError: X has been compiled by a more recent version of the Java Runtime (class file version 65.0), this version only recognizes up to 61.0";
        let h = analyze(log);
        assert_eq!(h[0].kind, CrashKind::WrongJava);
        assert!(h[0].advice.contains("Java 21"));
    }

    #[test]
    fn mixin_and_game_version() {
        assert_eq!(
            kinds("org.spongepowered.asm.mixin.transformer.throwables.MixinApplyError: Mixin [x.mixins.json:Y] FAILED"),
            vec![CrashKind::MixinFailure]
        );
        assert_eq!(
            kinds("Mod 'foo' is not compatible with Minecraft 1.20.4"),
            vec![CrashKind::WrongGameVersion]
        );
        assert!(kinds("all fine").is_empty());
    }

    #[test]
    fn mod_problems() {
        assert_eq!(
            kinds("Incompatible mods found!\n Mod 'x' requires any version of 'y'"),
            vec![CrashKind::MissingModDependency]
        );
        assert_eq!(
            kinds("Found duplicate mods:"),
            vec![CrashKind::DuplicateMod]
        );
    }

    #[test]
    fn graphics_and_jvm() {
        assert_eq!(
            kinds("GLFW error 65542: WGL: The driver does not appear to support OpenGL"),
            vec![CrashKind::GraphicsDriver]
        );
        assert!(kinds("# A fatal error has been detected by the Java Runtime Environment:\n# hs_err_pid123.log").contains(&CrashKind::JvmCrash));
    }

    #[test]
    fn clean_log_has_no_hints() {
        assert!(analyze("[main/INFO]: Setting user: Steve").is_empty());
    }
}
