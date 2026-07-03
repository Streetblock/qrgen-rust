#![no_std]

extern crate alloc;

mod tables;

use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use tables::{ALIGNMENT_PATTERN_POSITIONS, RS_BLOCKS, RsGroup};

const ALPHANUMERIC_CHARSET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ $%*+-./:";
const PAD_CODEWORDS: [u8; 2] = [0xec, 0x11];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCorrectionLevel {
    L,
    M,
    Q,
    H,
}

impl ErrorCorrectionLevel {
    fn format_bits(self) -> u8 {
        match self {
            Self::L => 1,
            Self::M => 0,
            Self::Q => 3,
            Self::H => 2,
        }
    }

    fn rs_groups(self, version: u8) -> &'static [RsGroup] {
        let version = &RS_BLOCKS[(version - 1) as usize];
        match self {
            Self::L => version.l,
            Self::M => version.m,
            Self::Q => version.q,
            Self::H => version.h,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QrMode {
    Auto,
    Numeric,
    Alphanumeric,
    Byte,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteEncoding {
    Utf8,
    Iso8859_1,
    Windows1252,
}

impl ByteEncoding {
    fn eci_assignment_number(self) -> u32 {
        match self {
            Self::Iso8859_1 => 3,
            Self::Windows1252 => 23,
            Self::Utf8 => 26,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QrOptions {
    pub error_correction_level: ErrorCorrectionLevel,
    pub min_version: u8,
    pub max_version: u8,
    pub mask: Option<u8>,
    pub mode: QrMode,
    pub encoding: ByteEncoding,
    pub eci: bool,
}

impl Default for QrOptions {
    fn default() -> Self {
        Self {
            error_correction_level: ErrorCorrectionLevel::Q,
            min_version: 1,
            max_version: 40,
            mask: None,
            mode: QrMode::Auto,
            encoding: ByteEncoding::Utf8,
            eci: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QrCode {
    pub version: u8,
    pub size: usize,
    pub error_correction_level: ErrorCorrectionLevel,
    modules: Vec<bool>,
}

impl QrCode {
    pub fn module(&self, x: usize, y: usize) -> Option<bool> {
        if x >= self.size || y >= self.size {
            return None;
        }
        Some(self.modules[y * self.size + x])
    }

    pub fn modules(&self) -> &[bool] {
        &self.modules
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrSegment {
    Numeric(String),
    Alphanumeric(String),
    Byte {
        bytes: Vec<u8>,
        encoding: Option<ByteEncoding>,
    },
}

impl QrSegment {
    pub fn numeric(data: &str) -> Result<Self, QrError> {
        if !is_numeric(data) {
            return Err(QrError::InvalidNumericSegment);
        }
        Ok(Self::Numeric(data.to_string()))
    }

    pub fn alphanumeric(data: &str) -> Result<Self, QrError> {
        if !is_alphanumeric(data) {
            return Err(QrError::InvalidAlphanumericSegment);
        }
        Ok(Self::Alphanumeric(data.to_string()))
    }

    pub fn byte(data: &str, encoding: ByteEncoding) -> Result<Self, QrError> {
        Ok(Self::Byte {
            bytes: encode_text(data, encoding)?,
            encoding: Some(encoding),
        })
    }

    pub fn bytes(bytes: &[u8]) -> Self {
        Self::Byte {
            bytes: bytes.to_vec(),
            encoding: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QrError {
    EmptyData,
    InvalidVersionRange,
    InvalidMask,
    DataTooLarge,
    InvalidNumericSegment,
    InvalidAlphanumericSegment,
    UnsupportedCharacter { ch: char, encoding: ByteEncoding },
}

impl fmt::Display for QrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyData => write!(f, "QR data must be a non-empty string."),
            Self::InvalidVersionRange => {
                write!(f, "QR versions must be between 1 and 40, with min <= max.")
            }
            Self::InvalidMask => write!(f, "QR mask must be between 0 and 7."),
            Self::DataTooLarge => {
                write!(f, "Input is too large for the configured QR version range.")
            }
            Self::InvalidNumericSegment => {
                write!(f, "Numeric QR segments may only contain digits 0-9.")
            }
            Self::InvalidAlphanumericSegment => {
                write!(
                    f,
                    "Alphanumeric QR segments contain unsupported characters."
                )
            }
            Self::UnsupportedCharacter { ch, encoding } => {
                write!(f, "Character {ch:?} cannot be encoded as {encoding:?}.")
            }
        }
    }
}

pub fn encode_text_qr(data: &str, options: QrOptions) -> Result<QrCode, QrError> {
    if data.is_empty() {
        return Err(QrError::EmptyData);
    }
    validate_options(options)?;
    let candidates = create_segment_candidates(data, options)?;
    encode_candidates(&candidates, options)
}

pub fn encode_segments(segments: &[QrSegment], options: QrOptions) -> Result<QrCode, QrError> {
    if segments.is_empty() {
        return Err(QrError::EmptyData);
    }
    validate_options(options)?;
    let internal_segments = segments
        .iter()
        .cloned()
        .map(public_to_internal)
        .collect::<Result<Vec<_>, _>>()?;
    let candidates = vec![with_eci_segments(internal_segments, options)];
    encode_candidates(&candidates, options)
}

fn validate_options(options: QrOptions) -> Result<(), QrError> {
    if options.min_version == 0
        || options.max_version > 40
        || options.min_version > options.max_version
    {
        return Err(QrError::InvalidVersionRange);
    }
    if let Some(mask) = options.mask
        && mask > 7
    {
        return Err(QrError::InvalidMask);
    }
    Ok(())
}

fn encode_candidates(
    candidates: &[Vec<InternalSegment>],
    options: QrOptions,
) -> Result<QrCode, QrError> {
    let mut selected_version = 0;
    let mut selected_segments = None;

    for version in options.min_version..=options.max_version {
        let capacity = data_capacity_bits(version, options.error_correction_level);
        let mut best: Option<(&[InternalSegment], usize)> = None;

        for candidate in candidates {
            let needed = segments_bit_length(candidate, version);
            if best.is_none_or(|(_, best_bits)| needed < best_bits) {
                best = Some((candidate.as_slice(), needed));
            }
        }

        if let Some((segments, needed)) = best
            && needed <= capacity
        {
            selected_version = version;
            selected_segments = Some(segments.to_vec());
            break;
        }
    }

    let version = selected_version;
    let segments = selected_segments.ok_or(QrError::DataTooLarge)?;
    let modules = build_matrix(
        &segments,
        version,
        options.error_correction_level,
        options.mask,
    );

    Ok(QrCode {
        version,
        size: version as usize * 4 + 17,
        error_correction_level: options.error_correction_level,
        modules,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum InternalSegment {
    Numeric(String),
    Alphanumeric(String),
    Byte {
        bytes: Vec<u8>,
        encoding: Option<ByteEncoding>,
    },
    Eci(u32),
}

fn create_segment_candidates(
    data: &str,
    options: QrOptions,
) -> Result<Vec<Vec<InternalSegment>>, QrError> {
    if options.mode != QrMode::Auto {
        let segment = match options.mode {
            QrMode::Numeric => public_to_internal(QrSegment::numeric(data)?)?,
            QrMode::Alphanumeric => public_to_internal(QrSegment::alphanumeric(data)?)?,
            QrMode::Byte => public_to_internal(QrSegment::byte(data, options.encoding)?)?,
            QrMode::Auto => unreachable!(),
        };
        return Ok(vec![with_eci_segments(vec![segment], options)]);
    }

    let auto = create_auto_segments(data, options.encoding)?;
    let byte = vec![public_to_internal(QrSegment::byte(
        data,
        options.encoding,
    )?)?];
    if auto.len() == 1 && matches!(auto[0], InternalSegment::Byte { .. }) {
        Ok(vec![with_eci_segments(auto, options)])
    } else {
        Ok(vec![
            with_eci_segments(auto, options),
            with_eci_segments(byte, options),
        ])
    }
}

fn create_auto_segments(
    data: &str,
    encoding: ByteEncoding,
) -> Result<Vec<InternalSegment>, QrError> {
    if is_numeric(data) {
        return Ok(vec![InternalSegment::Numeric(data.to_string())]);
    }
    if is_alphanumeric(data) {
        return Ok(vec![InternalSegment::Alphanumeric(data.to_string())]);
    }

    let mut segments = Vec::new();
    let mut current_mode: Option<QrMode> = None;
    let mut current_text = String::new();

    for ch in data.chars() {
        let next_mode = if is_alphanumeric_char(ch) {
            QrMode::Alphanumeric
        } else {
            QrMode::Byte
        };
        if let Some(mode) = current_mode
            && mode != next_mode
            && !current_text.is_empty()
        {
            push_auto_segment(&mut segments, mode, &current_text, encoding)?;
            current_text.clear();
        }
        current_mode = Some(next_mode);
        current_text.push(ch);
    }

    if let Some(mode) = current_mode {
        push_auto_segment(&mut segments, mode, &current_text, encoding)?;
    }

    Ok(segments)
}

fn push_auto_segment(
    segments: &mut Vec<InternalSegment>,
    mode: QrMode,
    text: &str,
    encoding: ByteEncoding,
) -> Result<(), QrError> {
    match mode {
        QrMode::Alphanumeric => segments.push(InternalSegment::Alphanumeric(text.to_string())),
        QrMode::Byte => segments.push(InternalSegment::Byte {
            bytes: encode_text(text, encoding)?,
            encoding: Some(encoding),
        }),
        _ => unreachable!(),
    }
    Ok(())
}

fn public_to_internal(segment: QrSegment) -> Result<InternalSegment, QrError> {
    match segment {
        QrSegment::Numeric(text) => {
            if !is_numeric(&text) {
                Err(QrError::InvalidNumericSegment)
            } else {
                Ok(InternalSegment::Numeric(text))
            }
        }
        QrSegment::Alphanumeric(text) => {
            if !is_alphanumeric(&text) {
                Err(QrError::InvalidAlphanumericSegment)
            } else {
                Ok(InternalSegment::Alphanumeric(text))
            }
        }
        QrSegment::Byte { bytes, encoding } => Ok(InternalSegment::Byte { bytes, encoding }),
    }
}

fn with_eci_segments(segments: Vec<InternalSegment>, options: QrOptions) -> Vec<InternalSegment> {
    if !options.eci {
        return segments;
    }

    let mut result = Vec::new();
    let mut current_encoding = None;
    for segment in segments {
        if let InternalSegment::Byte {
            encoding: Some(encoding),
            ..
        } = segment
            && current_encoding != Some(encoding)
        {
            result.push(InternalSegment::Eci(encoding.eci_assignment_number()));
            current_encoding = Some(encoding);
        }
        result.push(segment);
    }
    result
}

fn encode_text(data: &str, encoding: ByteEncoding) -> Result<Vec<u8>, QrError> {
    match encoding {
        ByteEncoding::Utf8 => Ok(data.as_bytes().to_vec()),
        ByteEncoding::Iso8859_1 => data
            .chars()
            .map(|ch| {
                let value = ch as u32;
                if value <= 0xff {
                    Ok(value as u8)
                } else {
                    Err(QrError::UnsupportedCharacter { ch, encoding })
                }
            })
            .collect(),
        ByteEncoding::Windows1252 => data
            .chars()
            .map(|ch| encode_windows_1252(ch).ok_or(QrError::UnsupportedCharacter { ch, encoding }))
            .collect(),
    }
}

fn encode_windows_1252(ch: char) -> Option<u8> {
    let cp = ch as u32;
    if cp <= 0x7f || (0xa0..=0xff).contains(&cp) {
        return Some(cp as u8);
    }
    match cp {
        0x20ac => Some(0x80),
        0x201a => Some(0x82),
        0x0192 => Some(0x83),
        0x201e => Some(0x84),
        0x2026 => Some(0x85),
        0x2020 => Some(0x86),
        0x2021 => Some(0x87),
        0x02c6 => Some(0x88),
        0x2030 => Some(0x89),
        0x0160 => Some(0x8a),
        0x2039 => Some(0x8b),
        0x0152 => Some(0x8c),
        0x017d => Some(0x8e),
        0x2018 => Some(0x91),
        0x2019 => Some(0x92),
        0x201c => Some(0x93),
        0x201d => Some(0x94),
        0x2022 => Some(0x95),
        0x2013 => Some(0x96),
        0x2014 => Some(0x97),
        0x02dc => Some(0x98),
        0x2122 => Some(0x99),
        0x0161 => Some(0x9a),
        0x203a => Some(0x9b),
        0x0153 => Some(0x9c),
        0x017e => Some(0x9e),
        0x0178 => Some(0x9f),
        _ => None,
    }
}

fn data_capacity_bits(version: u8, ecl: ErrorCorrectionLevel) -> usize {
    ecl.rs_groups(version)
        .iter()
        .map(|group| group.count as usize * group.data_count as usize * 8)
        .sum()
}

#[derive(Debug, Clone, Copy)]
struct RsBlock {
    total_count: usize,
    data_count: usize,
    ecc_count: usize,
}

fn rs_blocks(version: u8, ecl: ErrorCorrectionLevel) -> Vec<RsBlock> {
    let mut blocks = Vec::new();
    for group in ecl.rs_groups(version) {
        for _ in 0..group.count {
            blocks.push(RsBlock {
                total_count: group.total_count as usize,
                data_count: group.data_count as usize,
                ecc_count: (group.total_count - group.data_count) as usize,
            });
        }
    }
    blocks
}

fn create_codewords(
    segments: &[InternalSegment],
    version: u8,
    ecl: ErrorCorrectionLevel,
) -> Vec<u8> {
    let blocks = rs_blocks(version, ecl);
    let mut bit_buffer = Vec::new();
    append_segments(&mut bit_buffer, segments, version);

    let data_capacity_bits = data_capacity_bits(version, ecl);
    let terminator = core::cmp::min(4, data_capacity_bits.saturating_sub(bit_buffer.len()));
    append_bits(&mut bit_buffer, 0, terminator as u8);
    while bit_buffer.len() % 8 != 0 {
        bit_buffer.push(0);
    }

    let mut data_codewords = Vec::new();
    for chunk in bit_buffer.chunks(8) {
        let mut value = 0u8;
        for bit in chunk {
            value = (value << 1) | *bit;
        }
        data_codewords.push(value);
    }

    while data_codewords.len() < data_capacity_bits / 8 {
        data_codewords.push(PAD_CODEWORDS[data_codewords.len() % 2]);
    }

    let mut data_blocks = Vec::new();
    let mut offset = 0;
    for block in &blocks {
        data_blocks.push(data_codewords[offset..offset + block.data_count].to_vec());
        offset += block.data_count;
    }

    let ecc_blocks: Vec<Vec<u8>> = data_blocks
        .iter()
        .zip(blocks.iter())
        .map(|(block_data, block)| reed_solomon_remainder(block_data, block.ecc_count))
        .collect();

    let max_data_count = data_blocks.iter().map(Vec::len).max().unwrap_or(0);
    let max_ecc_count = ecc_blocks.iter().map(Vec::len).max().unwrap_or(0);
    let total_codewords: usize = blocks.iter().map(|block| block.total_count).sum();
    let mut codewords = Vec::with_capacity(total_codewords);

    for i in 0..max_data_count {
        for block in &data_blocks {
            if let Some(value) = block.get(i) {
                codewords.push(*value);
            }
        }
    }

    for i in 0..max_ecc_count {
        for block in &ecc_blocks {
            if let Some(value) = block.get(i) {
                codewords.push(*value);
            }
        }
    }

    codewords
}

fn append_segments(bit_buffer: &mut Vec<u8>, segments: &[InternalSegment], version: u8) {
    for segment in segments {
        match segment {
            InternalSegment::Eci(assignment_number) => {
                append_bits(bit_buffer, 0x7, 4);
                append_eci_assignment_number(bit_buffer, *assignment_number);
            }
            InternalSegment::Numeric(text) => {
                append_bits(bit_buffer, 0x1, 4);
                append_bits(
                    bit_buffer,
                    text.len() as u32,
                    character_count_bits(segment, version),
                );
                append_numeric_segment(bit_buffer, text);
            }
            InternalSegment::Alphanumeric(text) => {
                append_bits(bit_buffer, 0x2, 4);
                append_bits(
                    bit_buffer,
                    text.len() as u32,
                    character_count_bits(segment, version),
                );
                append_alphanumeric_segment(bit_buffer, text);
            }
            InternalSegment::Byte { bytes, .. } => {
                append_bits(bit_buffer, 0x4, 4);
                append_bits(
                    bit_buffer,
                    bytes.len() as u32,
                    character_count_bits(segment, version),
                );
                for value in bytes {
                    append_bits(bit_buffer, *value as u32, 8);
                }
            }
        }
    }
}

fn append_numeric_segment(bit_buffer: &mut Vec<u8>, text: &str) {
    for chunk in text.as_bytes().chunks(3) {
        let mut value = 0u32;
        for digit in chunk {
            value = value * 10 + (digit - b'0') as u32;
        }
        let length = match chunk.len() {
            3 => 10,
            2 => 7,
            _ => 4,
        };
        append_bits(bit_buffer, value, length);
    }
}

fn append_alphanumeric_segment(bit_buffer: &mut Vec<u8>, text: &str) {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let first = alphanumeric_value(bytes[i]) as u32;
        if i + 1 < bytes.len() {
            let second = alphanumeric_value(bytes[i + 1]) as u32;
            append_bits(bit_buffer, first * 45 + second, 11);
            i += 2;
        } else {
            append_bits(bit_buffer, first, 6);
            i += 1;
        }
    }
}

fn append_eci_assignment_number(bit_buffer: &mut Vec<u8>, assignment_number: u32) {
    if assignment_number < 0x80 {
        append_bits(bit_buffer, assignment_number, 8);
    } else if assignment_number < 0x4000 {
        append_bits(bit_buffer, 0x8000 | assignment_number, 16);
    } else {
        append_bits(bit_buffer, 0xc00000 | assignment_number, 24);
    }
}

fn segments_bit_length(segments: &[InternalSegment], version: u8) -> usize {
    segments
        .iter()
        .map(|segment| match segment {
            InternalSegment::Eci(assignment_number) => {
                4 + eci_assignment_number_bit_length(*assignment_number)
            }
            _ => {
                4 + character_count_bits(segment, version) as usize
                    + segment_data_bit_length(segment)
            }
        })
        .sum()
}

fn eci_assignment_number_bit_length(assignment_number: u32) -> usize {
    if assignment_number < 0x80 {
        8
    } else if assignment_number < 0x4000 {
        16
    } else {
        24
    }
}

fn character_count_bits(segment: &InternalSegment, version: u8) -> u8 {
    let group = if version < 10 {
        0
    } else if version < 27 {
        1
    } else {
        2
    };
    match segment {
        InternalSegment::Numeric(_) => [10, 12, 14][group],
        InternalSegment::Alphanumeric(_) => [9, 11, 13][group],
        InternalSegment::Byte { .. } => [8, 16, 16][group],
        InternalSegment::Eci(_) => 0,
    }
}

fn segment_data_bit_length(segment: &InternalSegment) -> usize {
    match segment {
        InternalSegment::Numeric(text) => {
            let full_groups = text.len() / 3;
            match text.len() % 3 {
                1 => full_groups * 10 + 4,
                2 => full_groups * 10 + 7,
                _ => full_groups * 10,
            }
        }
        InternalSegment::Alphanumeric(text) => (text.len() / 2) * 11 + (text.len() % 2) * 6,
        InternalSegment::Byte { bytes, .. } => bytes.len() * 8,
        InternalSegment::Eci(_) => 0,
    }
}

fn build_matrix(
    segments: &[InternalSegment],
    version: u8,
    ecl: ErrorCorrectionLevel,
    mask_preference: Option<u8>,
) -> Vec<bool> {
    let size = version as usize * 4 + 17;
    let mut modules = vec![None; size * size];
    let mut is_function = vec![false; size * size];

    draw_function_patterns(&mut modules, &mut is_function, version);
    draw_codewords(
        &mut modules,
        &is_function,
        &create_codewords(segments, version, ecl),
    );

    let selected_mask = if let Some(mask) = mask_preference {
        mask
    } else {
        let mut best_mask = 0;
        let mut best_penalty = usize::MAX;
        for mask in 0..8 {
            let mut candidate = modules.clone();
            apply_mask(&mut candidate, &is_function, mask);
            draw_format_bits(&mut candidate, &mut is_function.clone(), ecl, mask);
            if version >= 7 {
                draw_version_bits(&mut candidate, &mut is_function.clone(), version);
            }
            let penalty = penalty_score(&candidate, size);
            if penalty < best_penalty {
                best_penalty = penalty;
                best_mask = mask;
            }
        }
        best_mask
    };

    apply_mask(&mut modules, &is_function, selected_mask);
    draw_format_bits(&mut modules, &mut is_function, ecl, selected_mask);
    if version >= 7 {
        draw_version_bits(&mut modules, &mut is_function, version);
    }

    modules
        .into_iter()
        .map(|value| value.unwrap_or(false))
        .collect()
}

fn draw_function_patterns(modules: &mut [Option<bool>], is_function: &mut [bool], version: u8) {
    let size = version as usize * 4 + 17;
    draw_finder_pattern(modules, is_function, size, 3, 3);
    draw_finder_pattern(modules, is_function, size, size - 4, 3);
    draw_finder_pattern(modules, is_function, size, 3, size - 4);

    for i in 0..size {
        if !is_function[index(size, i, 6)] {
            set_function_module(modules, is_function, size, i, 6, i % 2 == 0);
        }
        if !is_function[index(size, 6, i)] {
            set_function_module(modules, is_function, size, 6, i, i % 2 == 0);
        }
    }

    for &row in ALIGNMENT_PATTERN_POSITIONS[(version - 1) as usize] {
        for &column in ALIGNMENT_PATTERN_POSITIONS[(version - 1) as usize] {
            let row = row as usize;
            let column = column as usize;
            let overlaps_finder = (row == 6 && (column == 6 || column == size - 7))
                || (row == size - 7 && column == 6);
            if !overlaps_finder {
                draw_alignment_pattern(modules, is_function, size, column, row);
            }
        }
    }

    set_function_module(modules, is_function, size, 8, size - 8, true);

    for i in 0..9 {
        if i != 6 {
            set_function_module(modules, is_function, size, 8, i, false);
            set_function_module(modules, is_function, size, i, 8, false);
        }
    }
    for i in 0..8 {
        set_function_module(modules, is_function, size, size - 1 - i, 8, false);
        if i < 7 {
            set_function_module(modules, is_function, size, 8, size - 1 - i, false);
        }
    }

    if version >= 7 {
        for i in 0..6 {
            for j in 0..3 {
                set_function_module(modules, is_function, size, size - 11 + j, i, false);
                set_function_module(modules, is_function, size, i, size - 11 + j, false);
            }
        }
    }
}

fn draw_finder_pattern(
    modules: &mut [Option<bool>],
    is_function: &mut [bool],
    size: usize,
    center_x: usize,
    center_y: usize,
) {
    for dy in -4isize..=4 {
        for dx in -4isize..=4 {
            let x = center_x as isize + dx;
            let y = center_y as isize + dy;
            if x >= 0 && x < size as isize && y >= 0 && y < size as isize {
                let max_distance = core::cmp::max(dx.unsigned_abs(), dy.unsigned_abs());
                set_function_module(
                    modules,
                    is_function,
                    size,
                    x as usize,
                    y as usize,
                    max_distance != 2 && max_distance != 4,
                );
            }
        }
    }
}

fn draw_alignment_pattern(
    modules: &mut [Option<bool>],
    is_function: &mut [bool],
    size: usize,
    center_x: usize,
    center_y: usize,
) {
    for dy in -2isize..=2 {
        for dx in -2isize..=2 {
            let distance = core::cmp::max(dx.unsigned_abs(), dy.unsigned_abs());
            set_function_module(
                modules,
                is_function,
                size,
                (center_x as isize + dx) as usize,
                (center_y as isize + dy) as usize,
                distance != 1,
            );
        }
    }
}

fn draw_codewords(modules: &mut [Option<bool>], is_function: &[bool], codewords: &[u8]) {
    let size = integer_sqrt(modules.len());
    let mut bits = Vec::with_capacity(codewords.len() * 8);
    for codeword in codewords {
        append_bits(&mut bits, *codeword as u32, 8);
    }

    let mut bit_index = 0;
    let mut right = size - 1;
    while right >= 1 {
        if right == 6 {
            right -= 1;
        }
        for vertical_index in 0..size {
            let upward = ((right + 1) & 2) == 0;
            let y = if upward {
                size - 1 - vertical_index
            } else {
                vertical_index
            };
            for dx in 0..2 {
                let x = right - dx;
                let idx = index(size, x, y);
                if !is_function[idx] {
                    modules[idx] = Some(bits.get(bit_index).copied().unwrap_or(0) == 1);
                    bit_index += 1;
                }
            }
        }
        if right < 2 {
            break;
        }
        right -= 2;
    }
}

fn apply_mask(modules: &mut [Option<bool>], is_function: &[bool], mask: u8) {
    let size = integer_sqrt(modules.len());
    for y in 0..size {
        for x in 0..size {
            let idx = index(size, x, y);
            if !is_function[idx] && mask_value(mask, x, y) {
                modules[idx] = Some(!modules[idx].unwrap_or(false));
            }
        }
    }
}

fn mask_value(mask: u8, x: usize, y: usize) -> bool {
    match mask {
        0 => (x + y).is_multiple_of(2),
        1 => y.is_multiple_of(2),
        2 => x.is_multiple_of(3),
        3 => (x + y).is_multiple_of(3),
        4 => (y / 2 + x / 3).is_multiple_of(2),
        5 => ((x * y) % 2) + ((x * y) % 3) == 0,
        6 => (((x * y) % 2) + ((x * y) % 3)).is_multiple_of(2),
        7 => (((x + y) % 2) + ((x * y) % 3)).is_multiple_of(2),
        _ => false,
    }
}

fn draw_format_bits(
    modules: &mut [Option<bool>],
    is_function: &mut [bool],
    ecl: ErrorCorrectionLevel,
    mask: u8,
) {
    let size = integer_sqrt(modules.len());
    let data = ((ecl.format_bits() as u32) << 3) | mask as u32;
    let mut rem = data;
    for _ in 0..10 {
        rem = (rem << 1) ^ (((rem >> 9) & 1) * 0x537);
    }
    let bits = ((data << 10) | rem) ^ 0x5412;

    for i in 0..=5 {
        set_function_module(modules, is_function, size, 8, i, get_bit(bits, i));
    }
    set_function_module(modules, is_function, size, 8, 7, get_bit(bits, 6));
    set_function_module(modules, is_function, size, 8, 8, get_bit(bits, 7));
    set_function_module(modules, is_function, size, 7, 8, get_bit(bits, 8));
    for i in 9..15 {
        set_function_module(modules, is_function, size, 14 - i, 8, get_bit(bits, i));
    }
    for i in 0..8 {
        set_function_module(
            modules,
            is_function,
            size,
            size - 1 - i,
            8,
            get_bit(bits, i),
        );
    }
    for i in 8..15 {
        set_function_module(
            modules,
            is_function,
            size,
            8,
            size - 15 + i,
            get_bit(bits, i),
        );
    }
    set_function_module(modules, is_function, size, 8, size - 8, true);
}

fn draw_version_bits(modules: &mut [Option<bool>], is_function: &mut [bool], version: u8) {
    let mut rem = version as u32;
    for _ in 0..12 {
        rem = (rem << 1) ^ (((rem >> 11) & 1) * 0x1f25);
    }
    let bits = ((version as u32) << 12) | rem;
    let size = integer_sqrt(modules.len());

    for i in 0..18 {
        let bit = get_bit(bits, i);
        let a = size - 11 + (i % 3);
        let b = i / 3;
        set_function_module(modules, is_function, size, a, b, bit);
        set_function_module(modules, is_function, size, b, a, bit);
    }
}

fn penalty_score(modules: &[Option<bool>], size: usize) -> usize {
    let mut penalty = 0;

    for y in 0..size {
        let mut run_color = false;
        let mut run_length = 0;
        for x in 0..size {
            let color = modules[index(size, x, y)].unwrap_or(false);
            if x == 0 || color != run_color {
                run_color = color;
                run_length = 1;
            } else {
                run_length += 1;
                penalty += if run_length == 5 {
                    3
                } else if run_length > 5 {
                    1
                } else {
                    0
                };
            }
        }
    }

    for x in 0..size {
        let mut run_color = false;
        let mut run_length = 0;
        for y in 0..size {
            let color = modules[index(size, x, y)].unwrap_or(false);
            if y == 0 || color != run_color {
                run_color = color;
                run_length = 1;
            } else {
                run_length += 1;
                penalty += if run_length == 5 {
                    3
                } else if run_length > 5 {
                    1
                } else {
                    0
                };
            }
        }
    }

    for y in 0..size - 1 {
        for x in 0..size - 1 {
            let color = modules[index(size, x, y)].unwrap_or(false);
            if color == modules[index(size, x + 1, y)].unwrap_or(false)
                && color == modules[index(size, x, y + 1)].unwrap_or(false)
                && color == modules[index(size, x + 1, y + 1)].unwrap_or(false)
            {
                penalty += 3;
            }
        }
    }

    for y in 0..size {
        for x in 0..size - 10 {
            if matches_pattern_line(|i| modules[index(size, x + i, y)].unwrap_or(false)) {
                penalty += 40;
            }
        }
    }

    for x in 0..size {
        for y in 0..size - 10 {
            if matches_pattern_line(|i| modules[index(size, x, y + i)].unwrap_or(false)) {
                penalty += 40;
            }
        }
    }

    let dark_modules = modules
        .iter()
        .filter(|module| module.unwrap_or(false))
        .count();
    let percentage = dark_modules * 100 / (size * size);
    penalty += percentage.abs_diff(50) / 5 * 10;

    penalty
}

fn matches_pattern_line(get_value: impl Fn(usize) -> bool) -> bool {
    const A: [bool; 11] = [
        true, false, true, true, true, false, true, false, false, false, false,
    ];
    const B: [bool; 11] = [
        false, false, false, false, true, false, true, true, true, false, true,
    ];
    A.iter()
        .enumerate()
        .all(|(index, value)| get_value(index) == *value)
        || B.iter()
            .enumerate()
            .all(|(index, value)| get_value(index) == *value)
}

fn reed_solomon_remainder(data: &[u8], degree: usize) -> Vec<u8> {
    let divisor = reed_solomon_generator(degree);
    let mut result = vec![0; degree];

    for value in data {
        let factor = *value ^ result.remove(0);
        result.push(0);
        for (index, coefficient) in divisor.iter().enumerate() {
            result[index] ^= multiply_finite_field(*coefficient, factor);
        }
    }

    result
}

fn reed_solomon_generator(degree: usize) -> Vec<u8> {
    let mut result = vec![1u8];
    let mut root = 1u8;
    for _ in 0..degree {
        let mut next = vec![0; result.len() + 1];
        for (index, value) in result.iter().enumerate() {
            next[index] ^= multiply_finite_field(*value, root);
            next[index + 1] ^= *value;
        }
        result = next;
        root = multiply_finite_field(root, 0x02);
    }
    result.pop();
    result.reverse();
    result
}

fn multiply_finite_field(x: u8, y: u8) -> u8 {
    let mut z = 0u16;
    for i in (0..8).rev() {
        z = (z << 1) ^ (((z >> 7) & 1) * 0x11d);
        if ((y >> i) & 1) != 0 {
            z ^= x as u16;
        }
    }
    z as u8
}

fn append_bits(bit_buffer: &mut Vec<u8>, value: u32, length: u8) {
    for i in (0..length).rev() {
        bit_buffer.push(((value >> i) & 1) as u8);
    }
}

fn set_function_module(
    modules: &mut [Option<bool>],
    is_function: &mut [bool],
    size: usize,
    x: usize,
    y: usize,
    value: bool,
) {
    let idx = index(size, x, y);
    modules[idx] = Some(value);
    is_function[idx] = true;
}

fn get_bit(value: u32, index: usize) -> bool {
    ((value >> index) & 1) != 0
}

fn index(size: usize, x: usize, y: usize) -> usize {
    y * size + x
}

fn integer_sqrt(value: usize) -> usize {
    let mut candidate = 1;
    while candidate * candidate < value {
        candidate += 1;
    }
    candidate
}

fn is_numeric(data: &str) -> bool {
    !data.is_empty() && data.as_bytes().iter().all(u8::is_ascii_digit)
}

fn is_alphanumeric(data: &str) -> bool {
    !data.is_empty() && data.chars().all(is_alphanumeric_char)
}

fn is_alphanumeric_char(ch: char) -> bool {
    ch.is_ascii() && ALPHANUMERIC_CHARSET.contains(&(ch as u8))
}

fn alphanumeric_value(byte: u8) -> u8 {
    ALPHANUMERIC_CHARSET
        .iter()
        .position(|value| *value == byte)
        .unwrap_or(0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_basic_qr_matrix() {
        let qr = encode_text_qr("HELLO", QrOptions::default()).unwrap();
        assert_eq!(qr.version, 1);
        assert_eq!(qr.size, 21);
        assert_eq!(qr.modules().len(), 21 * 21);
        assert!(qr.module(0, 0).is_some());
        assert_eq!(qr.module(qr.size, 0), None);
        assert_eq!(qr.module(0, qr.size), None);
    }

    #[test]
    fn supports_versions_above_10() {
        let qr = encode_text_qr(
            &"a".repeat(180),
            QrOptions {
                error_correction_level: ErrorCorrectionLevel::Q,
                ..QrOptions::default()
            },
        )
        .unwrap();
        assert!(qr.version > 10);
    }

    #[test]
    fn compresses_numeric_and_alphanumeric() {
        let numeric = encode_text_qr(
            "123456789012345678901234567890",
            QrOptions {
                error_correction_level: ErrorCorrectionLevel::H,
                max_version: 2,
                ..QrOptions::default()
            },
        )
        .unwrap();
        let alphanumeric = encode_text_qr(
            "HELLO WORLD 12345",
            QrOptions {
                error_correction_level: ErrorCorrectionLevel::H,
                max_version: 2,
                ..QrOptions::default()
            },
        )
        .unwrap();
        assert_eq!(numeric.version, 2);
        assert_eq!(alphanumeric.version, 2);
    }

    #[test]
    fn can_force_byte_mode() {
        let auto = encode_text_qr(
            &"A".repeat(180),
            QrOptions {
                error_correction_level: ErrorCorrectionLevel::Q,
                ..QrOptions::default()
            },
        )
        .unwrap();
        let byte = encode_text_qr(
            &"A".repeat(180),
            QrOptions {
                error_correction_level: ErrorCorrectionLevel::Q,
                mode: QrMode::Byte,
                ..QrOptions::default()
            },
        )
        .unwrap();
        assert!(auto.version < byte.version);
    }

    #[test]
    fn supports_latin1_and_manual_segments() {
        let latin1 = encode_text_qr(
            "\u{00C4}\u{00C4}\u{00C4}",
            QrOptions {
                mode: QrMode::Byte,
                encoding: ByteEncoding::Iso8859_1,
                ..QrOptions::default()
            },
        )
        .unwrap();
        assert_eq!(latin1.version, 1);

        let segments = [
            QrSegment::numeric("123456").unwrap(),
            QrSegment::alphanumeric("HELLO").unwrap(),
            QrSegment::byte("\u{00C4}", ByteEncoding::Iso8859_1).unwrap(),
            QrSegment::bytes(&[0x20, 0x41]),
        ];
        let qr = encode_segments(&segments, QrOptions::default()).unwrap();
        assert!(qr.version <= 2);
    }
}
