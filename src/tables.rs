#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RsGroup {
    pub count: u8,
    pub total_count: u16,
    pub data_count: u16,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct VersionRsBlocks {
    pub l: &'static [RsGroup],
    pub m: &'static [RsGroup],
    pub q: &'static [RsGroup],
    pub h: &'static [RsGroup],
}

pub(crate) static RS_BLOCKS: [VersionRsBlocks; 40] = [
    VersionRsBlocks {
        l: &[RsGroup {
            count: 1,
            total_count: 26,
            data_count: 19,
        }],
        m: &[RsGroup {
            count: 1,
            total_count: 26,
            data_count: 16,
        }],
        q: &[RsGroup {
            count: 1,
            total_count: 26,
            data_count: 13,
        }],
        h: &[RsGroup {
            count: 1,
            total_count: 26,
            data_count: 9,
        }],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 1,
            total_count: 44,
            data_count: 34,
        }],
        m: &[RsGroup {
            count: 1,
            total_count: 44,
            data_count: 28,
        }],
        q: &[RsGroup {
            count: 1,
            total_count: 44,
            data_count: 22,
        }],
        h: &[RsGroup {
            count: 1,
            total_count: 44,
            data_count: 16,
        }],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 1,
            total_count: 70,
            data_count: 55,
        }],
        m: &[RsGroup {
            count: 1,
            total_count: 70,
            data_count: 44,
        }],
        q: &[RsGroup {
            count: 2,
            total_count: 35,
            data_count: 17,
        }],
        h: &[RsGroup {
            count: 2,
            total_count: 35,
            data_count: 13,
        }],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 1,
            total_count: 100,
            data_count: 80,
        }],
        m: &[RsGroup {
            count: 2,
            total_count: 50,
            data_count: 32,
        }],
        q: &[RsGroup {
            count: 2,
            total_count: 50,
            data_count: 24,
        }],
        h: &[RsGroup {
            count: 4,
            total_count: 25,
            data_count: 9,
        }],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 1,
            total_count: 134,
            data_count: 108,
        }],
        m: &[RsGroup {
            count: 2,
            total_count: 67,
            data_count: 43,
        }],
        q: &[
            RsGroup {
                count: 2,
                total_count: 33,
                data_count: 15,
            },
            RsGroup {
                count: 2,
                total_count: 34,
                data_count: 16,
            },
        ],
        h: &[
            RsGroup {
                count: 2,
                total_count: 33,
                data_count: 11,
            },
            RsGroup {
                count: 2,
                total_count: 34,
                data_count: 12,
            },
        ],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 2,
            total_count: 86,
            data_count: 68,
        }],
        m: &[RsGroup {
            count: 4,
            total_count: 43,
            data_count: 27,
        }],
        q: &[RsGroup {
            count: 4,
            total_count: 43,
            data_count: 19,
        }],
        h: &[RsGroup {
            count: 4,
            total_count: 43,
            data_count: 15,
        }],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 2,
            total_count: 98,
            data_count: 78,
        }],
        m: &[RsGroup {
            count: 4,
            total_count: 49,
            data_count: 31,
        }],
        q: &[
            RsGroup {
                count: 2,
                total_count: 32,
                data_count: 14,
            },
            RsGroup {
                count: 4,
                total_count: 33,
                data_count: 15,
            },
        ],
        h: &[
            RsGroup {
                count: 4,
                total_count: 39,
                data_count: 13,
            },
            RsGroup {
                count: 1,
                total_count: 40,
                data_count: 14,
            },
        ],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 2,
            total_count: 121,
            data_count: 97,
        }],
        m: &[
            RsGroup {
                count: 2,
                total_count: 60,
                data_count: 38,
            },
            RsGroup {
                count: 2,
                total_count: 61,
                data_count: 39,
            },
        ],
        q: &[
            RsGroup {
                count: 4,
                total_count: 40,
                data_count: 18,
            },
            RsGroup {
                count: 2,
                total_count: 41,
                data_count: 19,
            },
        ],
        h: &[
            RsGroup {
                count: 4,
                total_count: 40,
                data_count: 14,
            },
            RsGroup {
                count: 2,
                total_count: 41,
                data_count: 15,
            },
        ],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 2,
            total_count: 146,
            data_count: 116,
        }],
        m: &[
            RsGroup {
                count: 3,
                total_count: 58,
                data_count: 36,
            },
            RsGroup {
                count: 2,
                total_count: 59,
                data_count: 37,
            },
        ],
        q: &[
            RsGroup {
                count: 4,
                total_count: 36,
                data_count: 16,
            },
            RsGroup {
                count: 4,
                total_count: 37,
                data_count: 17,
            },
        ],
        h: &[
            RsGroup {
                count: 4,
                total_count: 36,
                data_count: 12,
            },
            RsGroup {
                count: 4,
                total_count: 37,
                data_count: 13,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 2,
                total_count: 86,
                data_count: 68,
            },
            RsGroup {
                count: 2,
                total_count: 87,
                data_count: 69,
            },
        ],
        m: &[
            RsGroup {
                count: 4,
                total_count: 69,
                data_count: 43,
            },
            RsGroup {
                count: 1,
                total_count: 70,
                data_count: 44,
            },
        ],
        q: &[
            RsGroup {
                count: 6,
                total_count: 43,
                data_count: 19,
            },
            RsGroup {
                count: 2,
                total_count: 44,
                data_count: 20,
            },
        ],
        h: &[
            RsGroup {
                count: 6,
                total_count: 43,
                data_count: 15,
            },
            RsGroup {
                count: 2,
                total_count: 44,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 4,
            total_count: 101,
            data_count: 81,
        }],
        m: &[
            RsGroup {
                count: 1,
                total_count: 80,
                data_count: 50,
            },
            RsGroup {
                count: 4,
                total_count: 81,
                data_count: 51,
            },
        ],
        q: &[
            RsGroup {
                count: 4,
                total_count: 50,
                data_count: 22,
            },
            RsGroup {
                count: 4,
                total_count: 51,
                data_count: 23,
            },
        ],
        h: &[
            RsGroup {
                count: 3,
                total_count: 36,
                data_count: 12,
            },
            RsGroup {
                count: 8,
                total_count: 37,
                data_count: 13,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 2,
                total_count: 116,
                data_count: 92,
            },
            RsGroup {
                count: 2,
                total_count: 117,
                data_count: 93,
            },
        ],
        m: &[
            RsGroup {
                count: 6,
                total_count: 58,
                data_count: 36,
            },
            RsGroup {
                count: 2,
                total_count: 59,
                data_count: 37,
            },
        ],
        q: &[
            RsGroup {
                count: 4,
                total_count: 46,
                data_count: 20,
            },
            RsGroup {
                count: 6,
                total_count: 47,
                data_count: 21,
            },
        ],
        h: &[
            RsGroup {
                count: 7,
                total_count: 42,
                data_count: 14,
            },
            RsGroup {
                count: 4,
                total_count: 43,
                data_count: 15,
            },
        ],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 4,
            total_count: 133,
            data_count: 107,
        }],
        m: &[
            RsGroup {
                count: 8,
                total_count: 59,
                data_count: 37,
            },
            RsGroup {
                count: 1,
                total_count: 60,
                data_count: 38,
            },
        ],
        q: &[
            RsGroup {
                count: 8,
                total_count: 44,
                data_count: 20,
            },
            RsGroup {
                count: 4,
                total_count: 45,
                data_count: 21,
            },
        ],
        h: &[
            RsGroup {
                count: 12,
                total_count: 33,
                data_count: 11,
            },
            RsGroup {
                count: 4,
                total_count: 34,
                data_count: 12,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 3,
                total_count: 145,
                data_count: 115,
            },
            RsGroup {
                count: 1,
                total_count: 146,
                data_count: 116,
            },
        ],
        m: &[
            RsGroup {
                count: 4,
                total_count: 64,
                data_count: 40,
            },
            RsGroup {
                count: 5,
                total_count: 65,
                data_count: 41,
            },
        ],
        q: &[
            RsGroup {
                count: 11,
                total_count: 36,
                data_count: 16,
            },
            RsGroup {
                count: 5,
                total_count: 37,
                data_count: 17,
            },
        ],
        h: &[
            RsGroup {
                count: 11,
                total_count: 36,
                data_count: 12,
            },
            RsGroup {
                count: 5,
                total_count: 37,
                data_count: 13,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 5,
                total_count: 109,
                data_count: 87,
            },
            RsGroup {
                count: 1,
                total_count: 110,
                data_count: 88,
            },
        ],
        m: &[
            RsGroup {
                count: 5,
                total_count: 65,
                data_count: 41,
            },
            RsGroup {
                count: 5,
                total_count: 66,
                data_count: 42,
            },
        ],
        q: &[
            RsGroup {
                count: 5,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 7,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 11,
                total_count: 36,
                data_count: 12,
            },
            RsGroup {
                count: 7,
                total_count: 37,
                data_count: 13,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 5,
                total_count: 122,
                data_count: 98,
            },
            RsGroup {
                count: 1,
                total_count: 123,
                data_count: 99,
            },
        ],
        m: &[
            RsGroup {
                count: 7,
                total_count: 73,
                data_count: 45,
            },
            RsGroup {
                count: 3,
                total_count: 74,
                data_count: 46,
            },
        ],
        q: &[
            RsGroup {
                count: 15,
                total_count: 43,
                data_count: 19,
            },
            RsGroup {
                count: 2,
                total_count: 44,
                data_count: 20,
            },
        ],
        h: &[
            RsGroup {
                count: 3,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 13,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 1,
                total_count: 135,
                data_count: 107,
            },
            RsGroup {
                count: 5,
                total_count: 136,
                data_count: 108,
            },
        ],
        m: &[
            RsGroup {
                count: 10,
                total_count: 74,
                data_count: 46,
            },
            RsGroup {
                count: 1,
                total_count: 75,
                data_count: 47,
            },
        ],
        q: &[
            RsGroup {
                count: 1,
                total_count: 50,
                data_count: 22,
            },
            RsGroup {
                count: 15,
                total_count: 51,
                data_count: 23,
            },
        ],
        h: &[
            RsGroup {
                count: 2,
                total_count: 42,
                data_count: 14,
            },
            RsGroup {
                count: 17,
                total_count: 43,
                data_count: 15,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 5,
                total_count: 150,
                data_count: 120,
            },
            RsGroup {
                count: 1,
                total_count: 151,
                data_count: 121,
            },
        ],
        m: &[
            RsGroup {
                count: 9,
                total_count: 69,
                data_count: 43,
            },
            RsGroup {
                count: 4,
                total_count: 70,
                data_count: 44,
            },
        ],
        q: &[
            RsGroup {
                count: 17,
                total_count: 50,
                data_count: 22,
            },
            RsGroup {
                count: 1,
                total_count: 51,
                data_count: 23,
            },
        ],
        h: &[
            RsGroup {
                count: 2,
                total_count: 42,
                data_count: 14,
            },
            RsGroup {
                count: 19,
                total_count: 43,
                data_count: 15,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 3,
                total_count: 141,
                data_count: 113,
            },
            RsGroup {
                count: 4,
                total_count: 142,
                data_count: 114,
            },
        ],
        m: &[
            RsGroup {
                count: 3,
                total_count: 70,
                data_count: 44,
            },
            RsGroup {
                count: 11,
                total_count: 71,
                data_count: 45,
            },
        ],
        q: &[
            RsGroup {
                count: 17,
                total_count: 47,
                data_count: 21,
            },
            RsGroup {
                count: 4,
                total_count: 48,
                data_count: 22,
            },
        ],
        h: &[
            RsGroup {
                count: 9,
                total_count: 39,
                data_count: 13,
            },
            RsGroup {
                count: 16,
                total_count: 40,
                data_count: 14,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 3,
                total_count: 135,
                data_count: 107,
            },
            RsGroup {
                count: 5,
                total_count: 136,
                data_count: 108,
            },
        ],
        m: &[
            RsGroup {
                count: 3,
                total_count: 67,
                data_count: 41,
            },
            RsGroup {
                count: 13,
                total_count: 68,
                data_count: 42,
            },
        ],
        q: &[
            RsGroup {
                count: 15,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 5,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 15,
                total_count: 43,
                data_count: 15,
            },
            RsGroup {
                count: 10,
                total_count: 44,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 4,
                total_count: 144,
                data_count: 116,
            },
            RsGroup {
                count: 4,
                total_count: 145,
                data_count: 117,
            },
        ],
        m: &[RsGroup {
            count: 17,
            total_count: 68,
            data_count: 42,
        }],
        q: &[
            RsGroup {
                count: 17,
                total_count: 50,
                data_count: 22,
            },
            RsGroup {
                count: 6,
                total_count: 51,
                data_count: 23,
            },
        ],
        h: &[
            RsGroup {
                count: 19,
                total_count: 46,
                data_count: 16,
            },
            RsGroup {
                count: 6,
                total_count: 47,
                data_count: 17,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 2,
                total_count: 139,
                data_count: 111,
            },
            RsGroup {
                count: 7,
                total_count: 140,
                data_count: 112,
            },
        ],
        m: &[RsGroup {
            count: 17,
            total_count: 74,
            data_count: 46,
        }],
        q: &[
            RsGroup {
                count: 7,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 16,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[RsGroup {
            count: 34,
            total_count: 37,
            data_count: 13,
        }],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 4,
                total_count: 151,
                data_count: 121,
            },
            RsGroup {
                count: 5,
                total_count: 152,
                data_count: 122,
            },
        ],
        m: &[
            RsGroup {
                count: 4,
                total_count: 75,
                data_count: 47,
            },
            RsGroup {
                count: 14,
                total_count: 76,
                data_count: 48,
            },
        ],
        q: &[
            RsGroup {
                count: 11,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 14,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 16,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 14,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 6,
                total_count: 147,
                data_count: 117,
            },
            RsGroup {
                count: 4,
                total_count: 148,
                data_count: 118,
            },
        ],
        m: &[
            RsGroup {
                count: 6,
                total_count: 73,
                data_count: 45,
            },
            RsGroup {
                count: 14,
                total_count: 74,
                data_count: 46,
            },
        ],
        q: &[
            RsGroup {
                count: 11,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 16,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 30,
                total_count: 46,
                data_count: 16,
            },
            RsGroup {
                count: 2,
                total_count: 47,
                data_count: 17,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 8,
                total_count: 132,
                data_count: 106,
            },
            RsGroup {
                count: 4,
                total_count: 133,
                data_count: 107,
            },
        ],
        m: &[
            RsGroup {
                count: 8,
                total_count: 75,
                data_count: 47,
            },
            RsGroup {
                count: 13,
                total_count: 76,
                data_count: 48,
            },
        ],
        q: &[
            RsGroup {
                count: 7,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 22,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 22,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 13,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 10,
                total_count: 142,
                data_count: 114,
            },
            RsGroup {
                count: 2,
                total_count: 143,
                data_count: 115,
            },
        ],
        m: &[
            RsGroup {
                count: 19,
                total_count: 74,
                data_count: 46,
            },
            RsGroup {
                count: 4,
                total_count: 75,
                data_count: 47,
            },
        ],
        q: &[
            RsGroup {
                count: 28,
                total_count: 50,
                data_count: 22,
            },
            RsGroup {
                count: 6,
                total_count: 51,
                data_count: 23,
            },
        ],
        h: &[
            RsGroup {
                count: 33,
                total_count: 46,
                data_count: 16,
            },
            RsGroup {
                count: 4,
                total_count: 47,
                data_count: 17,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 8,
                total_count: 152,
                data_count: 122,
            },
            RsGroup {
                count: 4,
                total_count: 153,
                data_count: 123,
            },
        ],
        m: &[
            RsGroup {
                count: 22,
                total_count: 73,
                data_count: 45,
            },
            RsGroup {
                count: 3,
                total_count: 74,
                data_count: 46,
            },
        ],
        q: &[
            RsGroup {
                count: 8,
                total_count: 53,
                data_count: 23,
            },
            RsGroup {
                count: 26,
                total_count: 54,
                data_count: 24,
            },
        ],
        h: &[
            RsGroup {
                count: 12,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 28,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 3,
                total_count: 147,
                data_count: 117,
            },
            RsGroup {
                count: 10,
                total_count: 148,
                data_count: 118,
            },
        ],
        m: &[
            RsGroup {
                count: 3,
                total_count: 73,
                data_count: 45,
            },
            RsGroup {
                count: 23,
                total_count: 74,
                data_count: 46,
            },
        ],
        q: &[
            RsGroup {
                count: 4,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 31,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 11,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 31,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 7,
                total_count: 146,
                data_count: 116,
            },
            RsGroup {
                count: 7,
                total_count: 147,
                data_count: 117,
            },
        ],
        m: &[
            RsGroup {
                count: 21,
                total_count: 73,
                data_count: 45,
            },
            RsGroup {
                count: 7,
                total_count: 74,
                data_count: 46,
            },
        ],
        q: &[
            RsGroup {
                count: 1,
                total_count: 53,
                data_count: 23,
            },
            RsGroup {
                count: 37,
                total_count: 54,
                data_count: 24,
            },
        ],
        h: &[
            RsGroup {
                count: 19,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 26,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 5,
                total_count: 145,
                data_count: 115,
            },
            RsGroup {
                count: 10,
                total_count: 146,
                data_count: 116,
            },
        ],
        m: &[
            RsGroup {
                count: 19,
                total_count: 75,
                data_count: 47,
            },
            RsGroup {
                count: 10,
                total_count: 76,
                data_count: 48,
            },
        ],
        q: &[
            RsGroup {
                count: 15,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 25,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 23,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 25,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 13,
                total_count: 145,
                data_count: 115,
            },
            RsGroup {
                count: 3,
                total_count: 146,
                data_count: 116,
            },
        ],
        m: &[
            RsGroup {
                count: 2,
                total_count: 74,
                data_count: 46,
            },
            RsGroup {
                count: 29,
                total_count: 75,
                data_count: 47,
            },
        ],
        q: &[
            RsGroup {
                count: 42,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 1,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 23,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 28,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[RsGroup {
            count: 17,
            total_count: 145,
            data_count: 115,
        }],
        m: &[
            RsGroup {
                count: 10,
                total_count: 74,
                data_count: 46,
            },
            RsGroup {
                count: 23,
                total_count: 75,
                data_count: 47,
            },
        ],
        q: &[
            RsGroup {
                count: 10,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 35,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 19,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 35,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 17,
                total_count: 145,
                data_count: 115,
            },
            RsGroup {
                count: 1,
                total_count: 146,
                data_count: 116,
            },
        ],
        m: &[
            RsGroup {
                count: 14,
                total_count: 74,
                data_count: 46,
            },
            RsGroup {
                count: 21,
                total_count: 75,
                data_count: 47,
            },
        ],
        q: &[
            RsGroup {
                count: 29,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 19,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 11,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 46,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 13,
                total_count: 145,
                data_count: 115,
            },
            RsGroup {
                count: 6,
                total_count: 146,
                data_count: 116,
            },
        ],
        m: &[
            RsGroup {
                count: 14,
                total_count: 74,
                data_count: 46,
            },
            RsGroup {
                count: 23,
                total_count: 75,
                data_count: 47,
            },
        ],
        q: &[
            RsGroup {
                count: 44,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 7,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 59,
                total_count: 46,
                data_count: 16,
            },
            RsGroup {
                count: 1,
                total_count: 47,
                data_count: 17,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 12,
                total_count: 151,
                data_count: 121,
            },
            RsGroup {
                count: 7,
                total_count: 152,
                data_count: 122,
            },
        ],
        m: &[
            RsGroup {
                count: 12,
                total_count: 75,
                data_count: 47,
            },
            RsGroup {
                count: 26,
                total_count: 76,
                data_count: 48,
            },
        ],
        q: &[
            RsGroup {
                count: 39,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 14,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 22,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 41,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 6,
                total_count: 151,
                data_count: 121,
            },
            RsGroup {
                count: 14,
                total_count: 152,
                data_count: 122,
            },
        ],
        m: &[
            RsGroup {
                count: 6,
                total_count: 75,
                data_count: 47,
            },
            RsGroup {
                count: 34,
                total_count: 76,
                data_count: 48,
            },
        ],
        q: &[
            RsGroup {
                count: 46,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 10,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 2,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 64,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 17,
                total_count: 152,
                data_count: 122,
            },
            RsGroup {
                count: 4,
                total_count: 153,
                data_count: 123,
            },
        ],
        m: &[
            RsGroup {
                count: 29,
                total_count: 74,
                data_count: 46,
            },
            RsGroup {
                count: 14,
                total_count: 75,
                data_count: 47,
            },
        ],
        q: &[
            RsGroup {
                count: 49,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 10,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 24,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 46,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 4,
                total_count: 152,
                data_count: 122,
            },
            RsGroup {
                count: 18,
                total_count: 153,
                data_count: 123,
            },
        ],
        m: &[
            RsGroup {
                count: 13,
                total_count: 74,
                data_count: 46,
            },
            RsGroup {
                count: 32,
                total_count: 75,
                data_count: 47,
            },
        ],
        q: &[
            RsGroup {
                count: 48,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 14,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 42,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 32,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 20,
                total_count: 147,
                data_count: 117,
            },
            RsGroup {
                count: 4,
                total_count: 148,
                data_count: 118,
            },
        ],
        m: &[
            RsGroup {
                count: 40,
                total_count: 75,
                data_count: 47,
            },
            RsGroup {
                count: 7,
                total_count: 76,
                data_count: 48,
            },
        ],
        q: &[
            RsGroup {
                count: 43,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 22,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 10,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 67,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
    VersionRsBlocks {
        l: &[
            RsGroup {
                count: 19,
                total_count: 148,
                data_count: 118,
            },
            RsGroup {
                count: 6,
                total_count: 149,
                data_count: 119,
            },
        ],
        m: &[
            RsGroup {
                count: 18,
                total_count: 75,
                data_count: 47,
            },
            RsGroup {
                count: 31,
                total_count: 76,
                data_count: 48,
            },
        ],
        q: &[
            RsGroup {
                count: 34,
                total_count: 54,
                data_count: 24,
            },
            RsGroup {
                count: 34,
                total_count: 55,
                data_count: 25,
            },
        ],
        h: &[
            RsGroup {
                count: 20,
                total_count: 45,
                data_count: 15,
            },
            RsGroup {
                count: 61,
                total_count: 46,
                data_count: 16,
            },
        ],
    },
];

pub(crate) static ALIGNMENT_PATTERN_POSITIONS: [&[u8]; 40] = [
    &[],
    &[6, 18],
    &[6, 22],
    &[6, 26],
    &[6, 30],
    &[6, 34],
    &[6, 22, 38],
    &[6, 24, 42],
    &[6, 26, 46],
    &[6, 28, 50],
    &[6, 30, 54],
    &[6, 32, 58],
    &[6, 34, 62],
    &[6, 26, 46, 66],
    &[6, 26, 48, 70],
    &[6, 26, 50, 74],
    &[6, 30, 54, 78],
    &[6, 30, 56, 82],
    &[6, 30, 58, 86],
    &[6, 34, 62, 90],
    &[6, 28, 50, 72, 94],
    &[6, 26, 50, 74, 98],
    &[6, 30, 54, 78, 102],
    &[6, 28, 54, 80, 106],
    &[6, 32, 58, 84, 110],
    &[6, 30, 58, 86, 114],
    &[6, 34, 62, 90, 118],
    &[6, 26, 50, 74, 98, 122],
    &[6, 30, 54, 78, 102, 126],
    &[6, 26, 52, 78, 104, 130],
    &[6, 30, 56, 82, 108, 134],
    &[6, 34, 60, 86, 112, 138],
    &[6, 30, 58, 86, 114, 142],
    &[6, 34, 62, 90, 118, 146],
    &[6, 30, 54, 78, 102, 126, 150],
    &[6, 24, 50, 76, 102, 128, 154],
    &[6, 28, 54, 80, 106, 132, 158],
    &[6, 32, 58, 84, 110, 136, 162],
    &[6, 26, 54, 82, 110, 138, 166],
    &[6, 30, 58, 86, 114, 142, 170],
];
