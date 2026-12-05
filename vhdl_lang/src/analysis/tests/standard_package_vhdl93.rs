// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this file,
// You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Copyright (c) 2026, Olof Kraigher olof.kraigher@gmail.com

//! A project may replace library `std` with the VHDL-93 sources that come with its tools.
//! The VHDL-93 `std.standard` lacks what VHDL-2008 added to it, such as `BOOLEAN_VECTOR`.
//! Analysis must not require those declarations.

use crate::analysis::tests::check_no_diagnostics;
use crate::analysis::DesignRoot;
use crate::data::*;
use crate::standard::VHDLStandard;
use crate::syntax::test::CodeBuilder;
use std::path::Path;

/// The names VHDL-2008 added to `std.standard`.
const ADDED_IN_VHDL2008: [&str; 6] = [
    "BOOLEAN_VECTOR",
    "INTEGER_VECTOR",
    "REAL_VECTOR",
    "TIME_VECTOR",
    "RISING_EDGE",
    "FALLING_EDGE",
];

/// The real standard package without the lines that declare what VHDL-2008 added,
/// which leaves the VHDL-93 standard package.
fn vhdl93_standard_package() -> Source {
    let text = Latin1String::new(include_bytes!(
        "../../../../vhdl_libraries/std/standard.vhd"
    ))
    .to_string();

    let text = text
        .lines()
        .filter(|line| !ADDED_IN_VHDL2008.iter().any(|name| line.contains(name)))
        .collect::<Vec<_>>()
        .join("\n");

    assert!(
        !ADDED_IN_VHDL2008.iter().any(|name| text.contains(name)),
        "the standard package should no longer declare anything added in VHDL-2008"
    );
    assert!(text.contains("type BIT_VECTOR is"));
    Source::inline(Path::new("standard.vhd"), &text)
}

/// A root whose library `std` holds only the VHDL-93 standard package, plus `code` in
/// library `libname`, all parsed as VHDL-93.
fn analyze_against_vhdl93_standard(code: &str) -> Vec<Diagnostic> {
    let builder = CodeBuilder::with_standard(VHDLStandard::VHDL1993);
    let symbols = builder.symbols.clone();
    let mut root = DesignRoot::new(symbols.clone());

    root.add_design_file(
        symbols.symtab().insert_utf8("std"),
        builder
            .code_from_source(vhdl93_standard_package())
            .design_file(),
    );
    root.add_design_file(
        symbols.symtab().insert_utf8("libname"),
        builder.code(code).design_file(),
    );

    let mut diagnostics = Vec::new();
    root.analyze(&mut diagnostics);
    diagnostics
}

#[test]
fn vhdl93_standard_package_is_analyzed() {
    let diagnostics = analyze_against_vhdl93_standard(
        "
package uses_the_vhdl93_standard is
  constant yes     : boolean                := true;
  constant pattern : bit_vector(1 downto 0) := \"01\";
  constant masked  : bit_vector(1 downto 0) := pattern and \"10\";
  constant word    : string                 := \"text\";
  constant count   : natural                := 1;
  constant delay   : delay_length           := 1 ns;
  constant mode    : file_open_kind         := read_mode;
  constant level   : severity_level         := note;
end package;
",
    );

    check_no_diagnostics(&diagnostics);
}

#[test]
fn vhdl2008_additions_are_reported_against_a_vhdl93_standard() {
    // Without this, the test above would also pass against a build that analyzed nothing.
    let diagnostics = analyze_against_vhdl93_standard(
        "
package uses_a_vhdl2008_addition is
  constant flags : boolean_vector(0 to 1) := (true, false);
end package;
",
    );

    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message == "No declaration of 'boolean_vector'"),
        "expected the missing VHDL-2008 type to be reported, got {diagnostics:?}"
    );
}
