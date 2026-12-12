//! Classic Common Core. Branch alternatives are separate so each can have its own folder.
use egui_phosphor::regular as ico;

pub struct Project {
    pub rank: u8,
    pub name: &'static str,
    pub icon: &'static str,
    pub description: &'static str,
    pub checks: Checks,
}

pub enum Checks {
    Libft,
    Printf,
    Manual(&'static [&'static str]),
}

impl Checks {
    pub fn profile(&self) -> Option<&'static str> {
        match self {
            Self::Libft => Some("libft"),
            Self::Printf => Some("printf"),
            Self::Manual(_) => None,
        }
    }
    pub fn modes(&self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Libft => &[
                ("Standard", ""),
                ("Sanitizers", "--sanitize"),
                ("Stress", "--stress"),
            ],
            Self::Printf => &[("Standard", ""), ("Bonus", "--bonus"), ("Deep", "--deep")],
            Self::Manual(_) => &[],
        }
    }
}

macro_rules! project {
    ($rank:literal, $name:literal, $icon:ident, $desc:literal, $($task:literal),+) => {
        Project { rank:$rank, name:$name, icon:ico::$icon, description:$desc, checks:Checks::Manual(&[$($task),+]) }
    }
}
macro_rules! exam {
    ($rank:literal, $name:literal) => {
        project!(
            $rank,
            $name,
            EXAM,
            "Practice under timed exam conditions.",
            "Review the allowed functions and submission paths",
            "Complete a timed practice session",
            "Recheck edge cases without external tools"
        )
    };
}
pub const PROJECTS: &[Project] = &[
    Project {
        rank: 0,
        name: "Libft",
        icon: ico::BOOKS,
        description: "Build your own C library of essential functions.",
        checks: Checks::Libft,
    },
    Project {
        rank: 1,
        name: "ft_printf",
        icon: ico::TERMINAL,
        description: "Recreate formatted output with variadic arguments.",
        checks: Checks::Printf,
    },
    project!(
        1,
        "get_next_line",
        FILE_TEXT,
        "Read a file descriptor one line at a time.",
        "Test empty files and a final line without a newline",
        "Try buffer sizes of 1 and 4096",
        "Check for leaks on EOF and read errors"
    ),
    project!(
        1,
        "Born2beroot",
        HARD_DRIVES,
        "Configure a Linux virtual machine.",
        "Review disk partitions, users and groups",
        "Verify service settings and password policy",
        "Check monitoring output and the VM signature"
    ),
    project!(
        2,
        "push_swap",
        STACK,
        "Sort a stack with a limited set of operations.",
        "Reject invalid numbers and duplicates",
        "Check sorted inputs and small permutations",
        "Measure operation counts on 100 and 500 elements"
    ),
    project!(
        2,
        "pipex",
        FLOW_ARROW,
        "Connect processes with pipes and redirections.",
        "Compare output to shell pipelines",
        "Try missing files and unknown commands",
        "Check open descriptors and child exit codes"
    ),
    project!(
        2,
        "minitalk",
        CHAT_CIRCLE_DOTS,
        "Exchange messages using Unix signals.",
        "Send consecutive messages",
        "Test long strings and Unicode bytes",
        "Verify invalid PID handling"
    ),
    project!(
        2,
        "so_long",
        GAME_CONTROLLER,
        "Build a small tile-based 2D game.",
        "Reject invalid and unreachable maps",
        "Verify movement, collectibles and exit rules",
        "Close with Escape and the window button"
    ),
    project!(
        2,
        "FdF",
        MOUNTAINS,
        "Render a wireframe landscape from a height map.",
        "Check irregular and empty maps",
        "Verify line drawing and projections",
        "Check cleanup on exit"
    ),
    project!(
        2,
        "fract-ol",
        SPIRAL,
        "Explore fractals through interactive rendering.",
        "Check parameter parsing",
        "Test zoom at the cursor",
        "Verify rendering and window cleanup"
    ),
    exam!(2, "Exam Rank 02"),
    project!(
        3,
        "Philosophers",
        FORK_KNIFE,
        "Coordinate threads around shared resources.",
        "Test a single philosopher",
        "Verify meal limits and death timing",
        "Check for data races and deadlocks"
    ),
    project!(
        3,
        "minishell",
        TERMINAL_WINDOW,
        "Build a Unix shell with pipes and built-ins.",
        "Compare quoting and expansion with Bash",
        "Test pipes, redirections and built-ins",
        "Verify signals, descriptors and exit codes"
    ),
    exam!(3, "Exam Rank 03"),
    project!(
        4,
        "NetPractice",
        NETWORK,
        "Solve IPv4 addressing and routing exercises.",
        "Check subnet boundaries",
        "Trace each route in both directions",
        "Export and verify the configuration files"
    ),
    project!(
        4,
        "cub3D",
        CUBE,
        "Render a first-person scene with raycasting.",
        "Validate map boundaries and textures",
        "Check wall collisions and rotation",
        "Verify resource cleanup"
    ),
    project!(
        4,
        "miniRT",
        SPHERE,
        "Render a scene using ray tracing.",
        "Validate scene input",
        "Check intersections, shadows and lighting",
        "Test camera transforms and cleanup"
    ),
    project!(
        4,
        "CPP 00",
        BRACKETS_CURLY,
        "Classes, namespaces and member functions.",
        "Test interactive input and EOF",
        "Check class invariants",
        "Compile every exercise with C++98 flags"
    ),
    project!(
        4,
        "CPP 01",
        BRACKETS_CURLY,
        "Memory, pointers and references.",
        "Review object lifetimes",
        "Test file replacement edge cases",
        "Check allocation cleanup"
    ),
    project!(
        4,
        "CPP 02",
        BRACKETS_CURLY,
        "Operator overloading and fixed-point numbers.",
        "Verify canonical form",
        "Check arithmetic and comparisons",
        "Test boundary values"
    ),
    project!(
        4,
        "CPP 03",
        BRACKETS_CURLY,
        "Explore class inheritance.",
        "Check constructor and destructor order",
        "Test depleted energy and health",
        "Verify copying and assignment"
    ),
    project!(
        4,
        "CPP 04",
        BRACKETS_CURLY,
        "Polymorphism and abstract interfaces.",
        "Test virtual dispatch",
        "Verify deep copies",
        "Delete derived objects through base pointers"
    ),
    exam!(4, "Exam Rank 04"),
    project!(
        5,
        "CPP 05",
        BRACKETS_CURLY,
        "Exceptions and class hierarchies.",
        "Test grade limits",
        "Check authority to sign and execute",
        "Handle exceptions without leaks"
    ),
    project!(
        5,
        "CPP 06",
        BRACKETS_CURLY,
        "Use C++ casts and type identification.",
        "Test scalar conversion limits",
        "Round-trip serialized pointers",
        "Check runtime type identification"
    ),
    project!(
        5,
        "CPP 07",
        BRACKETS_CURLY,
        "Design generic templates.",
        "Instantiate multiple types",
        "Test arrays and bounds",
        "Review copies and const access"
    ),
    project!(
        5,
        "CPP 08",
        BRACKETS_CURLY,
        "Work with containers and iterators.",
        "Try empty and full containers",
        "Test span boundaries",
        "Verify iterator traversal"
    ),
    project!(
        5,
        "CPP 09",
        BRACKETS_CURLY,
        "Solve problems with the standard library.",
        "Test date and value parsing",
        "Check invalid stack expressions",
        "Compare sorted output and timings"
    ),
    project!(
        5,
        "Inception",
        STACK,
        "Orchestrate services with containers.",
        "Build from a clean state",
        "Verify network paths and volumes",
        "Restart services and confirm persistence"
    ),
    project!(
        5,
        "webserv",
        GLOBE,
        "Implement an HTTP server in C++.",
        "Test methods and error pages",
        "Verify concurrent connections",
        "Check uploads, body limits and CGI"
    ),
    project!(
        5,
        "ft_irc",
        CHATS,
        "Implement an IRC server in C++.",
        "Test registration and nicknames",
        "Verify channel modes and permissions",
        "Handle fragmented input and disconnects"
    ),
    exam!(5, "Exam Rank 05"),
    project!(
        6,
        "ft_transcendence",
        PING_PONG,
        "Build a multiplayer web application.",
        "Check the core game and tournament flows",
        "Test selected modules end to end",
        "Review the deployment and documentation"
    ),
    exam!(6, "Exam Rank 06"),
];

pub struct Suite(
    pub &'static str,
    pub &'static str,
    pub &'static str,
    pub &'static str,
);
const BUILD: Suite = Suite(
    "project",
    "Project structure",
    ico::PACKAGE,
    "Makefile, archive, headers, symbols and repository layout",
);
pub const LIBFT: &[Suite] = &[
    BUILD,
    Suite(
        "ctype",
        "Character checks",
        ico::TEXT_AA,
        "ft_isalpha, ft_isdigit, ft_isalnum, ft_isascii, ft_isprint, ft_toupper, ft_tolower",
    ),
    Suite(
        "string",
        "String operations",
        ico::QUOTES,
        "ft_strlen, ft_strchr, ft_strrchr, ft_strncmp, ft_strnstr, ft_strlcpy, ft_strlcat",
    ),
    Suite(
        "memory",
        "Memory operations",
        ico::CPU,
        "ft_memset, ft_bzero, ft_memcpy, ft_memmove, ft_memchr, ft_memcmp, ft_calloc, ft_strdup",
    ),
    Suite(
        "convert",
        "Conversions",
        ico::ARROWS_LEFT_RIGHT,
        "ft_atoi, ft_itoa",
    ),
    Suite(
        "alloc",
        "Allocation",
        ico::CUBE,
        "ft_substr, ft_strjoin, ft_strtrim, ft_split, ft_strmapi, ft_striteri",
    ),
    Suite(
        "output",
        "File descriptor output",
        ico::TERMINAL,
        "ft_putchar_fd, ft_putstr_fd, ft_putendl_fd, ft_putnbr_fd",
    ),
    Suite(
        "list",
        "Linked lists",
        ico::TREE_STRUCTURE,
        "ft_lstnew, ft_lstadd_front, ft_lstsize, ft_lstlast, ft_lstadd_back, ft_lstdelone, ft_lstclear, ft_lstiter, ft_lstmap",
    ),
];
pub const PRINTF: &[Suite] = &[
    BUILD,
    Suite(
        "printf",
        "Formatted output",
        ico::TERMINAL,
        "Characters, strings, numbers, pointers, percent signs and return values",
    ),
    Suite(
        "bonus",
        "Bonus formats",
        ico::STAR,
        "Width, precision and flags after mandatory checks pass",
    ),
];
