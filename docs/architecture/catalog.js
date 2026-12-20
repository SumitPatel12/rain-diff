// Generated with python3 docs/architecture/catalog.py
const catalog = {
 "rain-core": {
  "root": "crates/rain-core",
  "deps": [
   "blake3",
   "neo_frizbee",
   "pulldown-cmark",
   "serde",
   "serde_json",
   "unicode-width"
  ],
  "modules": {
   "brief.rs": [
    [
     "Cite",
     13,
     "/// A pointer from prose into the diff: `<repo>/<path>`, optional lines and side, optional thread.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Cite {\n    pub path: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub lines: Option<(u32, u32)>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub side: Option<Side>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub thread: Option<String>,\n}"
    ],
    [
     "RepoSha",
     25,
     "#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct RepoSha {\n    pub repo: String,\n    pub sha: String,\n}"
    ],
    [
     "Section",
     33,
     "/// One commentable block of Markdown.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Section {\n    #[serde(default)]\n    pub id: String,\n    pub text: String,\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub cites: Vec<Cite>,\n}"
    ],
    [
     "How",
     43,
     "#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct How {\n    #[serde(default)]\n    pub id: String,\n    pub title: String,\n    #[serde(default)]\n    pub text: String,\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub cites: Vec<Cite>,\n}"
    ],
    [
     "Invariant",
     55,
     "#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Invariant {\n    #[serde(default)]\n    pub id: String,\n    pub text: String,\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub enforced: Vec<Cite>,\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub tested: Vec<Cite>,\n}"
    ],
    [
     "NotCovered",
     67,
     "#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct NotCovered {\n    #[serde(default)]\n    pub id: String,\n    #[serde(default)]\n    pub text: String,\n    /// Globs of files the brief deliberately leaves out.\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub paths: Vec<String>,\n}"
    ],
    [
     "TourStep",
     79,
     "#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct TourStep {\n    #[serde(default)]\n    pub id: String,\n    pub title: String,\n    #[serde(default)]\n    pub text: String,\n    pub cite: Cite,\n}"
    ],
    [
     "BriefDoc",
     90,
     "#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct BriefDoc {\n    #[serde(default)]\n    pub format: String,\n    #[serde(default)]\n    pub title: String,\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub written_against: Vec<RepoSha>,\n    /// The observable outcome and any caveat a reader needs before diving into the code.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub plain_language: Option<Section>,\n    /// A short explanation of the mechanism, shared by both Overview views.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub core_logic: Option<Section>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub intent: Option<Section>,\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub how: Vec<How>,\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub invariants: Vec<Invariant>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub not_changed: Option<Section>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub not_covered: Option<NotCovered>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub verify: Option<Section>,\n    /// Empty means one step per `how[]` cite ([`BriefDoc::tour_steps`]).\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub tour: Vec<TourStep>,\n}"
    ],
    [
     "SectionRef",
     122,
     "/// A commentable section as the reader and the re-anchor rules see it.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct SectionRef<'a> {\n    pub id: &'a str,\n    /// `Intent`, `How 2 · The API records a voucher`, …\n    pub title: &'a str,\n    pub text: &'a str,\n}"
    ]
   ],
   "brief_md.rs": [
    [
     "BriefMdError",
     14,
     "/// Why a Markdown Brief was refused, at a 1-based line of the source.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct BriefMdError {\n    pub line: usize,\n    pub msg: String,\n}"
    ],
    [
     "Kind",
     30,
     "#[derive(Clone, Copy, PartialEq, Eq, Debug)]\nenum Kind {\n    PlainLanguage,\n    CoreLogic,\n    Intent,\n    How,\n    Invariants,\n    NotChanged,\n    NotCovered,\n    Verify,\n    Tour,\n}"
    ],
    [
     "Heading",
     57,
     "struct Heading {\n    level: u8,\n    title: String,\n    id: Option<String>,\n    /// From the `#` to the start of the line after the heading.\n    span: Range<usize>,\n}"
    ],
    [
     "Part",
     67,
     "/// A slice of the source with where it starts, so errors inside it name the document's line.\n#[derive(Clone, Copy)]\nstruct Part<'a> {\n    text: &'a str,\n    at: usize,\n}"
    ],
    [
     "Doc",
     72,
     "struct Doc<'a> {\n    src: &'a str,\n}"
    ],
    [
     "ProseScan",
     189,
     "/// References that may distract readers or require context from a ticket.\n#[derive(Default)]\npub struct ProseScan {\n    pub opaque_labels: Vec<String>,\n    pub has_bare_path: bool,\n}"
    ]
   ],
   "command.rs": [
    [
     "Command",
     5,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Command {\n    CursorDown,\n    CursorUp,\n    NextHunk,\n    PrevHunk,\n    NextFile,\n    PrevFile,\n    NextSection,\n    PrevSection,\n    Back,\n    Forward,\n    NextWaiting,\n    /// To where the block under the cursor moved to, or from.\n    OtherSideOfMove,\n    ViewedAndNext,\n    ToggleViewed,\n    MarkGroupViewed,\n    MarkAllViewed,\n    UndoAccept,\n    ToggleSplit,\n    LayoutAuto,\n    ToggleReaderMode,\n    ToggleList,\n    Zoom,\n    ToggleWholeFile,\n    ExpandAllContext,\n    CollapseAllContext,\n    CollapseAllFiles,\n    CollapseViewedFiles,\n    ExpandAllFiles,\n    FilterFiles,\n    ClearFilter,\n    Picker,\n    Palette,\n    Find,\n    ToggleFindFuzzy,\n    Comment,\n    Ask,\n    Reply,\n    Agree,\n    Dismiss,\n    Defer,\n    Conversation,\n    Map,\n    NextMapView,\n    PrevMapView,\n    Brief,\n    GoOverview,\n    GoChanges,\n    Tour,\n    ToggleVerify,\n    FinishReview,\n    KeySheet,\n    OpenInEditor,\n    CopyLocation,\n    CopyAll,\n    Reload,\n    ToggleTheme,\n    ToggleDensity,\n    DiagramPlayground,\n    Escape,\n}"
    ]
   ],
   "comments.rs": [
    [
     "Anchor",
     11,
     "/// Where a thread sits. Columns are 0-based char offsets into the line text.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(from = \"AnchorWire\", into = \"AnchorWire\")]\npub enum Anchor {\n    Line {\n        side: Side,\n        line: u32,\n    },\n    Range {\n        side: Side,\n        start: u32,\n        end: u32,\n    },\n    Span {\n        side: Side,\n        start_line: u32,\n        start_col: u32,\n        end_line: u32,\n        end_col: u32,\n    },\n}"
    ],
    [
     "LineSpec",
     60,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(untagged)]\nenum LineSpec {\n    One(u32),\n    Range { start: u32, end: u32 },\n}"
    ],
    [
     "Position",
     66,
     "#[derive(Clone, Copy, Debug, Serialize, Deserialize)]\nstruct Position {\n    side: Side,\n    line: LineSpec,\n}"
    ],
    [
     "SpanWire",
     73,
     "#[derive(Clone, Copy, Debug, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\nstruct SpanWire {\n    start_line: u32,\n    start_col: u32,\n    end_line: u32,\n    end_col: u32,\n}"
    ],
    [
     "AnchorWire",
     81,
     "#[derive(Clone, Copy, Debug, Serialize, Deserialize)]\nstruct AnchorWire {\n    position: Position,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    span: Option<SpanWire>,\n}"
    ],
    [
     "Disposition",
     148,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum Disposition {\n    Agree,\n    Dismiss,\n    Ask,\n    Defer,\n}"
    ],
    [
     "Message",
     168,
     "#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Message {\n    pub id: String,\n    pub body: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub author: Option<String>,\n    pub created_at: String,\n    pub updated_at: String,\n}"
    ],
    [
     "CodeSnapshot",
     180,
     "/// The anchored text as it was when the thread was posted. For artifact threads `content` is the\n/// section, node or note text instead of code.\n#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]\npub struct CodeSnapshot {\n    pub content: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub language: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub path: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub lines: Option<(u32, u32)>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub side: Option<Side>,\n    /// Up to two lines above and below the anchor, for ranking candidates when it moves.\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub before: Vec<String>,\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub after: Vec<String>,\n}"
    ],
    [
     "ThreadKind",
     245,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum ThreadKind {\n    #[default]\n    Comment,\n    Issue,\n    Question,\n    Nit,\n    Suggestion,\n    Praise,\n}"
    ],
    [
     "Prefix",
     270,
     "/// A parsed conventional-comment prefix: `F3 issue (blocking): rest`.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Prefix<'a> {\n    pub finding: Option<&'a str>,\n    pub kind: ThreadKind,\n    /// `(blocking)` → true, `(non-blocking)` → false, absent → None.\n    pub blocking: Option<bool>,\n    pub rest: &'a str,\n}"
    ],
    [
     "ThreadState",
     323,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum ThreadState {\n    #[default]\n    Open,\n    Addressed,\n    Resolved,\n    Dismissed,\n}"
    ],
    [
     "DismissReason",
     344,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum DismissReason {\n    FalsePositive,\n    OutOfScope,\n    Style,\n    Duplicate,\n    Other,\n}"
    ],
    [
     "AnchorState",
     374,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum AnchorState {\n    #[default]\n    Placed,\n    Moved,\n    Outdated,\n    Orphaned,\n}"
    ],
    [
     "AnchorHow",
     395,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum AnchorHow {\n    Exact,\n    Fuzzy,\n    Renamed,\n    SectionId,\n    NodeId,\n    Label,\n}"
    ],
    [
     "OrphanReason",
     419,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum OrphanReason {\n    LineDeleted,\n    FileDeleted,\n    FileRenamed,\n    ContentRewritten,\n    SectionRemoved,\n    NodeRemoved,\n    NoteRemoved,\n    Ambiguous,\n    /// The file is no longer part of the diff (its change was reverted), not deleted.\n    LeftDiff,\n}"
    ],
    [
     "Orphan",
     452,
     "/// Why and where an anchor was lost; `snapshot` is a copy of the post-time snapshot plus where it\n/// last sat, kept so the old code stays readable across rounds.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Orphan {\n    #[serde(alias = \"orphanReason\", deserialize_with = \"lenient_orphan_reason\")]\n    pub reason: OrphanReason,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub last_seen_sha: Option<String>,\n    pub snapshot: CodeSnapshot,\n    #[serde(default)]\n    pub at: String,\n}"
    ],
    [
     "TargetKind",
     464,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum TargetKind {\n    #[default]\n    Line,\n    File,\n    Pr,\n    Brief,\n    Node,\n    Note,\n}"
    ],
    [
     "Target",
     477,
     "/// What a thread is about when it is not (only) a line of code.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Target {\n    #[serde(deserialize_with = \"lenient_target_kind\")]\n    pub kind: TargetKind,\n    /// Brief section id (`how.2`).\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub section: Option<String>,\n    /// Selected text, or the section title when nothing was selected.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub quote: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub node: Option<String>,\n    /// The Map view the node was picked in.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub view: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub note: Option<String>,\n}"
    ],
    [
     "AnswerStatus",
     507,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum AnswerStatus {\n    #[default]\n    Queued,\n    Answering,\n    Answered,\n    Failed,\n    Timeout,\n    Cancelled,\n}"
    ],
    [
     "Answer",
     538,
     "/// The state of the agent's answer to a question thread.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Answer {\n    #[serde(deserialize_with = \"lenient_answer_status\")]\n    pub status: AnswerStatus,\n    /// `attached` or `launcher`.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub by: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub started_at: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub ended_at: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub error: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub message_id: Option<String>,\n}"
    ],
    [
     "Thread",
     557,
     "/// A conversation on an anchor: `messages[0]` opens it, the rest are replies.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Thread {\n    pub id: String,\n    pub file_path: String,\n    pub created_at: String,\n    pub updated_at: String,\n    #[serde(flatten)]\n    pub anchor: Anchor,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub code_snapshot: Option<CodeSnapshot>,\n    pub messages: Vec<Message>,\n    #[serde(default, deserialize_with = \"lenient\", skip_serializing_if = \"Option::is_none\")]\n    pub disposition: Option<Disposition>,\n    /// Repo id the thread belongs to; empty in single-repo sessions.\n    #[serde(default, skip_serializing_if = \"String::is_empty\")]\n    pub repo: String,\n    #[serde(default, skip_serializing_if = \"is_false\")]\n    pub outdated: bool,\n    /// The revision of the anchor's side when its snapshot was taken, so a later diff can map\n    /// the lines forward.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub commit: Option<String>,\n    /// Where the thread was first placed, once it has moved with its code.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub original: Option<Anchor>,\n    /// Stated kind; `None` on round-2 threads, read through [`Thread::kind`].\n    #[serde(default, deserialize_with = \"lenient\", skip_serializing_if = \"Option::is_none\")]\n    pub kind: Option<ThreadKind>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub blocking: Option<bool>,\n    #[serde(default, deserialize_with = \"lenient\", skip_serializing_if = \"is_default\")]\n    pub state: ThreadState,\n    /// The sha a state change refers to (`addressed` in `abc123`).\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub state_sha: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub state_at: Option<String>,\n    #[serde(default, deserialize_with = \"lenient\", skip_serializing_if = \"Option::is_none\")]\n    pub dismiss_reason: Option<DismissReason>,\n    /// Set through [`Thread::set_anchor_state`] so `outdated` stays in step.\n    #[serde(default, deserialize_with = \"lenient\", skip_serializing_if = \"is_default\")]\n    pub anchor_state: AnchorState,\n    #[serde(default, deserialize_with = \"lenient\", skip_serializing_if = \"Option::is_none\")]\n    pub anchor_how: Option<AnchorHow>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub orphan: Option<Orphan>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub target: Option<Target>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub answer: Option<Answer>,\n}"
    ],
    [
     "ImportBody",
     663,
     "/// The fields shared by thread and reply imports. `filePath` and `position` are required except\n/// on a reply that names its `threadId`.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct ImportBody {\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub id: Option<String>,\n    #[serde(default, skip_serializing_if = \"String::is_empty\")]\n    pub file_path: String,\n    #[serde(flatten, default, skip_serializing_if = \"Option::is_none\")]\n    pub anchor: Option<Anchor>,\n    pub body: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub author: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub created_at: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub updated_at: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub code_snapshot: Option<CodeSnapshot>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub repo: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub thread_id: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub kind: Option<ThreadKind>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub blocking: Option<bool>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub target: Option<Target>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub answer: Option<Answer>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub state: Option<ThreadState>,\n}"
    ],
    [
     "CommentImport",
     698,
     "/// difit's `CommentImport`: `{\"type\":\"thread\"|\"reply\", ...}`.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(tag = \"type\", rename_all = \"lowercase\")]\npub enum CommentImport {\n    Thread(ImportBody),\n    Reply(ImportBody),\n}"
    ],
    [
     "ViewedRecord",
     713,
     "#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct ViewedRecord {\n    #[serde(default, skip_serializing_if = \"String::is_empty\")]\n    pub repo: String,\n    pub file_path: String,\n    pub viewed_at: String,\n    pub diff_content_hash: String,\n    /// Hunks viewed one by one; empty when the whole file was.\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub hunks: Vec<HunkViewed>,\n}"
    ],
    [
     "HunkViewed",
     726,
     "/// A viewed hunk by its stable id and the hash of its text when viewed.\n#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]\npub struct HunkViewed {\n    pub id: String,\n    pub hash: String,\n}"
    ],
    [
     "Draft",
     734,
     "/// An unsent comment, kept across restarts.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Draft {\n    #[serde(default, skip_serializing_if = \"String::is_empty\")]\n    pub repo: String,\n    pub file_path: String,\n    #[serde(flatten)]\n    pub anchor: Anchor,\n    pub text: String,\n    /// The composer's mode and type: `question` for Question mode.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub kind: Option<ThreadKind>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub target: Option<Target>,\n}"
    ]
   ],
   "diff.rs": [
    [
     "Side",
     12,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum Side {\n    Old,\n    #[default]\n    New,\n}"
    ],
    [
     "LineKind",
     21,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\n#[repr(u8)]\npub enum LineKind {\n    #[default]\n    Context,\n    Added,\n    Removed,\n}"
    ],
    [
     "FileStatus",
     30,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum FileStatus {\n    #[default]\n    Modified,\n    Added,\n    Deleted,\n    Renamed,\n    Copied,\n}"
    ],
    [
     "LineRec",
     42,
     "/// One diff line. `old`/`new` are 1-based line numbers, 0 when the line has no number on that\n/// side; `start..end` is the line's byte range in [`FileDiff::text`].\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]\npub struct LineRec {\n    pub kind: LineKind,\n    pub old: u32,\n    pub new: u32,\n    pub start: u32,\n    pub end: u32,\n    pub no_newline: bool,\n}"
    ],
    [
     "Hunk",
     54,
     "/// `section` is the byte range in [`FileDiff::text`] of the text after the closing `@@`;\n/// `lines` indexes [`FileDiff::lines`].\n#[derive(Clone, Debug, PartialEq, Eq, Default)]\npub struct Hunk {\n    pub old_start: u32,\n    pub old_count: u32,\n    pub new_start: u32,\n    pub new_count: u32,\n    pub section: (u32, u32),\n    pub lines: Range<u32>,\n}"
    ],
    [
     "FileDiff",
     64,
     "#[derive(Clone, Debug, Default)]\npub struct FileDiff {\n    pub repo: u16,\n    pub path: String,\n    pub old_path: Option<String>,\n    pub status: FileStatus,\n    pub binary: bool,\n    pub generated: bool,\n    pub contents_unavailable: bool,\n    pub additions: u32,\n    pub deletions: u32,\n    /// Widest line in display columns (tabs = 4).\n    pub max_columns: u32,\n    /// Every hunk line's bytes (and hunk section texts), `'\\n'`-joined.\n    pub text: String,\n    pub lines: Vec<LineRec>,\n    pub hunks: Vec<Hunk>,\n    /// Whole old/new texts, present only once fetched (for expanding context).\n    pub old_text: Option<Arc<str>>,\n    pub new_text: Option<Arc<str>>,\n}"
    ],
    [
     "FileDiffBuilder",
     133,
     "#[derive(Debug, Default)]\npub struct FileDiffBuilder {\n    file: FileDiff,\n}"
    ],
    [
     "RepoInfo",
     220,
     "#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct RepoInfo {\n    /// The overview's repo id, or the folder leaf.\n    pub id: String,\n    pub dir: PathBuf,\n    pub name: String,\n    pub base: String,\n    pub target: String,\n    pub resolved_base: String,\n    pub resolved_target: String,\n    pub merge_base: bool,\n    pub repository_id: String,\n}"
    ],
    [
     "DiffSet",
     234,
     "#[derive(Clone, Debug, Default)]\npub struct DiffSet {\n    pub repos: Vec<RepoInfo>,\n    pub files: Vec<FileDiff>,\n    pub ignore_whitespace: bool,\n}"
    ]
   ],
   "formatting.rs": [
    [
     "Work",
     21,
     "/// What the check read on this thread so far; tests hold it to the length of the lines.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct Work {\n    /// Characters compared between the two sides, spaces and commas aside.\n    pub ink: u64,\n    /// Bytes the tokeniser's searches were given.\n    pub lexed: u64,\n}"
    ],
    [
     "Side",
     52,
     "/// What stops a side's line breaks from moving freely.\n#[derive(Default)]\nstruct Side<'a> {\n    tokens: Vec<Token<'a>>,\n    /// A `//` comment, a `#` line, or a line that ends where a statement may silently end.\n    bound_to_lines: bool,\n}"
    ]
   ],
   "fuzzy.rs": [
    [
     "Fit",
     39,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Fit {\n    /// Some term is not in the text at all.\n    Miss,\n    /// Every term is there, but one only as scattered letters.\n    Weak,\n    /// Higher is better.\n    Hit(i32),\n}"
    ],
    [
     "Term",
     57,
     "struct Term {\n    text: String,\n    chars: usize,\n    /// Typed with a capital, which then prefers capitals and the case typed.\n    cased: bool,\n    /// Typed with a `/`: a path, which the file name alone can't match.\n    path: bool,\n    /// Letters of the term a text may lack.\n    typos: u16,\n}"
    ],
    [
     "Query",
     68,
     "pub struct Query {\n    terms: Vec<Term>,\n    /// Tells a matcher its compiled terms are another query's.\n    stamp: u64,\n}"
    ],
    [
     "Matcher",
     122,
     "/// Scores texts against a [`Query`]. The query's terms are compiled on first use and kept, so\n/// a pass over many texts with one query allocates nothing more.\n#[derive(Default)]\npub struct Matcher {\n    lines: bool,\n    /// The query the compiled terms are for.\n    compiled_for: u64,\n    compiled: Vec<Compiled>,\n}"
    ],
    [
     "Compiled",
     131,
     "/// A term compiled for frizbee, twice for files: frizbee's bonus for a text's first letter\n/// suits a name or a label, but the first letter of a path is only a folder's.\nstruct Compiled {\n    name: neo_frizbee::Matcher,\n    path: Option<neo_frizbee::Matcher>,\n}"
    ]
   ],
   "hash.rs": [],
   "keymap.rs": [
    [
     "ChordKey",
     15,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum ChordKey {\n    /// A character as typed: letters lowercase, punctuation as it arrives (`?`, `]`).\n    Char(char),\n    Space,\n    Tab,\n    Enter,\n    Escape,\n    Backspace,\n    Delete,\n    Left,\n    Right,\n    Up,\n    Down,\n    Home,\n    End,\n    PageUp,\n    PageDown,\n    F(u8),\n}"
    ],
    [
     "Chord",
     105,
     "/// A key with its modifiers. Letters are stored lowercase with Shift; Shift on any other\n/// character is dropped, since the character already says it (`?` is Shift+/).\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub struct Chord {\n    pub key: ChordKey,\n    pub ctrl: bool,\n    pub shift: bool,\n    pub alt: bool,\n}"
    ],
    [
     "Shortcut",
     244,
     "/// What a command is bound to: one chord, or two pressed in turn (`g d`, `Ctrl+K Ctrl+S`).\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub struct Shortcut {\n    pub first: Chord,\n    pub then: Option<Chord>,\n}"
    ],
    [
     "Profile",
     305,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum Profile {\n    #[default]\n    Vim,\n    #[serde(rename = \"vscode\")]\n    VsCode,\n    JetBrains,\n}"
    ],
    [
     "Keymap",
     481,
     "/// A profile's defaults with overrides over them, indexed both ways.\n#[derive(Clone, Debug)]\npub struct Keymap {\n    profile: Profile,\n    by_chord: HashMap<Chord, Command>,\n    /// Two-key shortcuts, and the chords that start one.\n    by_pair: HashMap<(Chord, Chord), Command>,\n    starts: HashSet<Chord>,\n    by_cmd: HashMap<Command, Vec<Shortcut>>,\n}"
    ]
   ],
   "launch.rs": [
    [
     "RepoLaunch",
     6,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct RepoLaunch {\n    pub dir: PathBuf,\n    pub base: String,\n    pub target: String,\n    pub merge_base: bool,\n    pub include_untracked: bool,\n}"
    ],
    [
     "Launch",
     27,
     "#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct Launch {\n    /// Session name; the session file is `<sessions dir>/<session>.json`.\n    pub session: String,\n    pub repos: Vec<RepoLaunch>,\n    pub ignore_whitespace: bool,\n    pub port: Option<u16>,\n    /// Comment-import JSON files to load at start.\n    pub comments: Vec<PathBuf>,\n    pub overview: Option<PathBuf>,\n    /// `<repo>/<path>:<line>` to open at.\n    pub goto: Option<String>,\n    /// Start with an empty session instead of the saved one.\n    pub clean: bool,\n    /// A `.patch` file to show instead of running git.\n    pub fixture: Option<PathBuf>,\n    /// Context lines around each change; `None` is git's default of 3.\n    pub context: Option<u32>,\n    /// Another window holds the session: show it, never save it.\n    pub read_only: bool,\n    /// What else made the window read-only, for its status line.\n    pub read_only_reason: Option<String>,\n    /// What happened to the saved session at start (its backup was opened), for the status line.\n    pub session_notice: Option<String>,\n}"
    ]
   ],
   "lib.rs": [],
   "moves.rs": [
    [
     "Span",
     42,
     "/// A run of lines of one file: `start` indexes [`FileDiff::lines`].\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Span {\n    pub file: u32,\n    pub start: u32,\n    pub len: u32,\n}"
    ],
    [
     "Move",
     49,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Move {\n    pub from: Span,\n    pub to: Span,\n    /// The old number of the first removed line, and the new number of the first added one.\n    pub from_line: u32,\n    pub to_line: u32,\n    pub from_path: Arc<str>,\n    pub to_path: Arc<str>,\n    /// Some lines inside changed on the way.\n    pub edited: bool,\n}"
    ],
    [
     "MovedLine",
     80,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct MovedLine {\n    /// Its index in its file's lines.\n    pub line: u32,\n    /// Its move, an index into [`Moves::moves`].\n    pub mv: u32,\n    /// The line it is at the other end, in that file's lines; none for a line added or dropped\n    /// on the way.\n    pub partner: Option<u32>,\n    /// The same text at both ends, but for the whitespace around it.\n    pub exact: bool,\n}"
    ],
    [
     "Work",
     94,
     "/// How much the search did: a test reads it to check the work stays in step with the diff.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct Work {\n    /// Lines hashed.\n    pub lines: u64,\n    /// Lines compared or walked after that.\n    pub steps: u64,\n    /// The diff was past a cap, so no moves were looked for.\n    pub gave_up: bool,\n}"
    ],
    [
     "Moves",
     105,
     "/// Every move of a diff, and each file's moved lines.\n#[derive(Clone, Debug, Default)]\npub struct Moves {\n    pub moves: Vec<Move>,\n    /// Per file, its moved lines in line order.\n    lines: Vec<Vec<MovedLine>>,\n    pub work: Work,\n}"
    ],
    [
     "Lines",
     159,
     "/// The removed (or the added) lines of every file, numbered in file and line order.\n#[derive(Default)]\nstruct Lines {\n    /// Each line's hash; 0 for a line that matches nothing.\n    hash: Vec<u64>,\n    /// Letters and digits in each line, to 255.\n    alnum: Vec<u8>,\n    run: Vec<u32>,\n    runs: Vec<Run>,\n    taken: Vec<bool>,\n    last: Option<(u32, u32, u32)>,\n}"
    ],
    [
     "Run",
     171,
     "/// Lines that follow each other in a file: the first one's index there, and its number here.\nstruct Run {\n    file: u32,\n    first: u32,\n    at: u32,\n}"
    ],
    [
     "Stretch",
     221,
     "/// Removed lines `p..p + len` beside added lines `q..q + len`.\n#[derive(Clone, Copy)]\nstruct Stretch {\n    p: u32,\n    q: u32,\n    len: u32,\n}"
    ],
    [
     "Search",
     227,
     "struct Search<'a> {\n    files: &'a [FileDiff],\n    old: Lines,\n    new: Lines,\n    steps: u64,\n    budget: u64,\n}"
    ]
   ],
   "notes.rs": [
    [
     "NoteKind",
     10,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum NoteKind {\n    #[default]\n    Story,\n    File,\n    Line,\n}"
    ],
    [
     "Note",
     30,
     "/// `{\"id\",\"kind\",\"repo\"?,\"filePath\"?,\"position\"?,\"span\"?,\"title\"?,\"body\",\"author\"?,\"createdAt\",\"updatedAt\"}`.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Note {\n    #[serde(default)]\n    pub id: String,\n    pub kind: NoteKind,\n    /// Repo id; empty in single-repo sessions.\n    #[serde(default, skip_serializing_if = \"String::is_empty\")]\n    pub repo: String,\n    /// Empty for story notes.\n    #[serde(default, skip_serializing_if = \"String::is_empty\")]\n    pub file_path: String,\n    /// Set for line notes only.\n    #[serde(flatten, default, skip_serializing_if = \"Option::is_none\")]\n    pub anchor: Option<Anchor>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub title: Option<String>,\n    /// Markdown.\n    pub body: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub author: Option<String>,\n    #[serde(default)]\n    pub created_at: String,\n    #[serde(default)]\n    pub updated_at: String,\n    /// The anchored lines when a line note was posted, so it re-anchors like a thread.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub code_snapshot: Option<CodeSnapshot>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub commit: Option<String>,\n    #[serde(default, skip_serializing_if = \"is_placed\")]\n    pub anchor_state: AnchorState,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub anchor_how: Option<AnchorHow>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub orphan: Option<Orphan>,\n}"
    ]
   ],
   "overview.rs": [
    [
     "OverviewRepo",
     18,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct OverviewRepo {\n    pub id: String,\n    pub dir: String,\n    pub base: String,\n    /// A sha, or `WORKTREE` for uncommitted work on top of HEAD.\n    pub head: String,\n}"
    ],
    [
     "RiskLevel",
     28,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum RiskLevel {\n    Low,\n    Medium,\n    High,\n    Critical,\n}"
    ],
    [
     "ReadingOrderEntry",
     36,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct ReadingOrderEntry {\n    pub path: String,\n    pub why: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub risk: Option<RiskLevel>,\n}"
    ],
    [
     "GraphRevision",
     45,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum GraphRevision {\n    #[default]\n    Head,\n    Base,\n}"
    ],
    [
     "OverviewNote",
     53,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct OverviewNote {\n    pub id: String,\n    pub path: String,\n    pub start_line: u32,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub end_line: Option<u32>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub revision: Option<GraphRevision>,\n    pub text: String,\n}"
    ],
    [
     "IgnoreEntry",
     65,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct IgnoreEntry {\n    pub glob: String,\n    pub reason: String,\n}"
    ],
    [
     "RepoReadingOrder",
     71,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct RepoReadingOrder {\n    pub repo: String,\n    #[serde(default)]\n    pub review: Vec<ReadingOrderEntry>,\n    #[serde(default)]\n    pub ignore: Vec<IgnoreEntry>,\n}"
    ],
    [
     "PhaseStatus",
     81,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum PhaseStatus {\n    Done,\n    Pending,\n}"
    ],
    [
     "OverviewPhase",
     88,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct OverviewPhase {\n    pub id: String,\n    pub title: String,\n    pub status: PhaseStatus,\n    pub today: String,\n    pub proposed: String,\n    #[serde(default)]\n    pub node_ids: Vec<String>,\n}"
    ],
    [
     "OverviewDocument",
     100,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct OverviewDocument {\n    pub format: String,\n    pub title: String,\n    pub repos: Vec<OverviewRepo>,\n    pub graph: OverviewGraph,\n    #[serde(default)]\n    pub reading_order: Vec<RepoReadingOrder>,\n    #[serde(default)]\n    pub phases: Vec<OverviewPhase>,\n    #[serde(default)]\n    pub notes: Vec<OverviewNote>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub diagrams: Option<OverviewDiagrams>,\n    #[serde(flatten)]\n    pub extra: Extra,\n}"
    ],
    [
     "OverviewDiagrams",
     121,
     "/// The animated diagrams an overview may carry, each a document of its rain-lab schema (`tour`\n/// A, `flowchart` S, `lineage` B, `icicle` C), kept as JSON: rain-overview validates them and the\n/// app reads them into rain-lab's types.\n#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\npub struct OverviewDiagrams {\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub tour: Option<Value>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub flowchart: Option<Value>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub lineage: Option<Value>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub icicle: Option<Value>,\n}"
    ],
    [
     "GraphDelta",
     134,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum GraphDelta {\n    Added,\n    #[default]\n    Modified,\n    Removed,\n    Unchanged,\n}"
    ],
    [
     "GraphLens",
     144,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum GraphLens {\n    Architecture,\n    DataFlow,\n    DataModel,\n}"
    ],
    [
     "GraphFileRef",
     152,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct GraphFileRef {\n    pub path: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub start_line: Option<u32>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub end_line: Option<u32>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub revision: Option<GraphRevision>,\n}"
    ],
    [
     "GraphLane",
     163,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct GraphLane {\n    pub id: String,\n    pub label: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub subtitle: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub order: Option<u32>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub delta: Option<GraphDelta>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub summary: Option<String>,\n}"
    ],
    [
     "GraphNode",
     177,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct GraphNode {\n    pub id: String,\n    pub label: String,\n    pub kind: String,\n    pub delta: GraphDelta,\n    pub lane: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub group: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub subtitle: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub summary: Option<String>,\n    #[serde(default)]\n    pub files: Vec<GraphFileRef>,\n    #[serde(default)]\n    pub badges: Vec<String>,\n}"
    ],
    [
     "EdgeEmphasis",
     197,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum EdgeEmphasis {\n    #[default]\n    Normal,\n    Hero,\n    Muted,\n}"
    ],
    [
     "GraphEdge",
     205,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct GraphEdge {\n    pub id: String,\n    pub from: String,\n    pub to: String,\n    pub kind: String,\n    pub delta: GraphDelta,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub label: Option<String>,\n    #[serde(default)]\n    pub emphasis: EdgeEmphasis,\n    #[serde(default)]\n    pub animated: bool,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub summary: Option<String>,\n    #[serde(default)]\n    pub files: Vec<GraphFileRef>,\n}"
    ],
    [
     "MessageKind",
     225,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum MessageKind {\n    #[default]\n    Sync,\n    Async,\n    Return,\n    #[serde(rename = \"self\")]\n    SelfCall,\n}"
    ],
    [
     "GraphFlowMessage",
     235,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct GraphFlowMessage {\n    pub id: String,\n    pub from: String,\n    pub to: String,\n    pub label: String,\n    #[serde(default)]\n    pub kind: MessageKind,\n    pub delta: GraphDelta,\n    #[serde(default = \"yes\")]\n    pub animated: bool,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub repeat: Option<u32>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub note: Option<String>,\n    #[serde(default)]\n    pub files: Vec<GraphFileRef>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub payload: Option<Value>,\n}"
    ],
    [
     "FlowParticipant",
     256,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct FlowParticipant {\n    pub node: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub label: Option<String>,\n}"
    ],
    [
     "GraphFlow",
     263,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct GraphFlow {\n    pub id: String,\n    pub title: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub summary: Option<String>,\n    #[serde(default)]\n    pub delta: GraphDelta,\n    pub participants: Vec<FlowParticipant>,\n    pub messages: Vec<GraphFlowMessage>,\n}"
    ],
    [
     "GraphViewScope",
     276,
     "#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]\n#[serde(tag = \"kind\", rename_all = \"lowercase\")]\npub enum GraphViewScope {\n    #[default]\n    All,\n    Selection {\n        #[serde(default)]\n        lanes: Vec<String>,\n        #[serde(default)]\n        nodes: Vec<String>,\n        #[serde(default)]\n        edges: Vec<String>,\n        #[serde(default)]\n        flows: Vec<String>,\n        #[serde(default)]\n        tables: Vec<String>,\n    },\n}"
    ],
    [
     "GraphView",
     295,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct GraphView {\n    pub id: String,\n    pub title: String,\n    pub lens: GraphLens,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub summary: Option<String>,\n    #[serde(default)]\n    pub scope: GraphViewScope,\n    #[serde(default)]\n    pub default_open: bool,\n    #[serde(default)]\n    pub children: Vec<GraphView>,\n}"
    ],
    [
     "StepStage",
     311,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(tag = \"kind\", rename_all = \"lowercase\")]\npub enum StepStage {\n    View { view: String },\n    Flow { flow: String },\n}"
    ],
    [
     "StepFocus",
     318,
     "#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]\n#[serde(tag = \"kind\", rename_all = \"lowercase\")]\npub enum StepFocus {\n    #[default]\n    All,\n    Selection {\n        #[serde(default)]\n        lanes: Vec<String>,\n        #[serde(default)]\n        nodes: Vec<String>,\n        #[serde(default)]\n        edges: Vec<String>,\n        #[serde(default)]\n        messages: Vec<String>,\n        #[serde(default)]\n        tables: Vec<String>,\n    },\n}"
    ],
    [
     "CiteRef",
     337,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(tag = \"kind\", rename_all = \"lowercase\")]\npub enum CiteRef {\n    Node { node: String },\n    Message { flow: String, message: String },\n    View { view: String },\n    Flow { flow: String },\n    File { path: String },\n    Table { table: String },\n    Column { table: String, column: String },\n}"
    ],
    [
     "StepCite",
     348,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct StepCite {\n    pub text: String,\n    #[serde(rename = \"ref\")]\n    pub reference: CiteRef,\n}"
    ],
    [
     "StepDetail",
     355,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct StepDetail {\n    pub text: String,\n    pub cites: Vec<StepCite>,\n}"
    ],
    [
     "WalkthroughStep",
     361,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct WalkthroughStep {\n    pub id: String,\n    pub heading: String,\n    pub body: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub stage: Option<StepStage>,\n    #[serde(default)]\n    pub focus: StepFocus,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub detail: Option<StepDetail>,\n}"
    ],
    [
     "Walkthrough",
     374,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct Walkthrough {\n    pub steps: Vec<WalkthroughStep>,\n}"
    ],
    [
     "ColumnKey",
     380,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum ColumnKey {\n    Primary,\n    Foreign,\n    Index,\n}"
    ],
    [
     "GraphTableColumn",
     388,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct GraphTableColumn {\n    pub name: String,\n    #[serde(rename = \"type\")]\n    pub ty: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub key: Option<ColumnKey>,\n    pub delta: GraphDelta,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub previous_type: Option<String>,\n}"
    ],
    [
     "GraphTableIndex",
     400,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct GraphTableIndex {\n    pub name: String,\n    pub columns: Vec<String>,\n    #[serde(default)]\n    pub unique: bool,\n    pub delta: GraphDelta,\n    #[serde(default)]\n    pub files: Vec<GraphFileRef>,\n}"
    ],
    [
     "GraphTable",
     411,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct GraphTable {\n    pub id: String,\n    pub label: String,\n    pub store: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub name: Option<String>,\n    pub delta: GraphDelta,\n    #[serde(default)]\n    pub columns: Vec<GraphTableColumn>,\n    #[serde(default)]\n    pub indexes: Vec<GraphTableIndex>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub summary: Option<String>,\n    #[serde(default)]\n    pub files: Vec<GraphFileRef>,\n    #[serde(default)]\n    pub badges: Vec<String>,\n}"
    ],
    [
     "GraphStore",
     431,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct GraphStore {\n    pub id: String,\n    pub label: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub platform: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub order: Option<u32>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub delta: Option<GraphDelta>,\n}"
    ],
    [
     "GraphRelationEnd",
     443,
     "#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]\npub struct GraphRelationEnd {\n    pub table: String,\n    pub column: String,\n}"
    ],
    [
     "GraphRelation",
     449,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct GraphRelation {\n    pub id: String,\n    pub from: GraphRelationEnd,\n    pub to: GraphRelationEnd,\n    pub delta: GraphDelta,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub label: Option<String>,\n    #[serde(default = \"yes\")]\n    pub enforced: bool,\n}"
    ],
    [
     "GraphDataModel",
     461,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct GraphDataModel {\n    pub stores: Vec<GraphStore>,\n    pub tables: Vec<GraphTable>,\n    #[serde(default)]\n    pub relations: Vec<GraphRelation>,\n}"
    ],
    [
     "ChipTone",
     470,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum ChipTone {\n    #[default]\n    Neutral,\n    Added,\n    Modified,\n    Removed,\n    Hero,\n}"
    ],
    [
     "StatChip",
     480,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct StatChip {\n    pub label: String,\n    pub value: String,\n    #[serde(default)]\n    pub tone: ChipTone,\n}"
    ],
    [
     "GraphStats",
     489,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct GraphStats {\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub files_changed: Option<u32>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub additions: Option<u32>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub deletions: Option<u32>,\n    #[serde(default)]\n    pub chips: Vec<StatChip>,\n}"
    ],
    [
     "ProvenanceRepo",
     505,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct ProvenanceRepo {\n    pub owner: String,\n    pub name: String,\n    #[serde(default = \"github\")]\n    pub host: String,\n}"
    ],
    [
     "ProvenanceRev",
     513,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct ProvenanceRev {\n    pub sha: String,\n    #[serde(default, rename = \"ref\", skip_serializing_if = \"Option::is_none\")]\n    pub reference: Option<String>,\n}"
    ],
    [
     "Provenance",
     521,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Provenance {\n    pub repo: ProvenanceRepo,\n    pub base: ProvenanceRev,\n    pub head: ProvenanceRev,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub pull_request: Option<Value>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub generator: Option<Value>,\n}"
    ],
    [
     "OverviewGraph",
     534,
     "/// The PR Lens GraphDoc after zod's defaults.\n#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct OverviewGraph {\n    pub schema_version: String,\n    /// Always `graph`.\n    pub kind: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub id: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub generated_at: Option<String>,\n    pub title: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub summary: Option<String>,\n    pub lenses: Vec<GraphLens>,\n    pub provenance: Provenance,\n    pub lanes: Vec<GraphLane>,\n    pub nodes: Vec<GraphNode>,\n    #[serde(default)]\n    pub edges: Vec<GraphEdge>,\n    #[serde(default)]\n    pub flows: Vec<GraphFlow>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub data_model: Option<GraphDataModel>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub stats: Option<GraphStats>,\n    #[serde(default)]\n    pub views: Vec<GraphView>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub walkthrough: Option<Walkthrough>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub layout: Option<Value>,\n    #[serde(flatten)]\n    pub extra: Extra,\n}"
    ],
    [
     "RenderTarget",
     569,
     "/// One picture the overview can show: `view` and `flow` are exclusive; neither = the whole lens.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct RenderTarget {\n    pub lens: GraphLens,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub view: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub flow: Option<String>,\n    pub title: String,\n    pub depth: u32,\n}"
    ],
    [
     "OverviewCoverage",
     581,
     "#[derive(Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct OverviewCoverage {\n    pub repo: Option<String>,\n    pub review: Vec<String>,\n    pub missing_review: Vec<String>,\n    pub ignored: Vec<String>,\n    pub generated: Vec<String>,\n    pub uncovered: Vec<String>,\n    pub formatting_only: Vec<String>,\n}"
    ],
    [
     "AtlasBox",
     593,
     "/// difit's `Box` (renamed to stay clear of `std::boxed::Box`).\n#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]\npub struct AtlasBox {\n    pub x: f32,\n    pub y: f32,\n    pub width: f32,\n    pub height: f32,\n}"
    ],
    [
     "RenderAtlas",
     602,
     "#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]\n#[serde(default)]\npub struct RenderAtlas {\n    pub lanes: BTreeMap<String, AtlasBox>,\n    pub nodes: BTreeMap<String, AtlasBox>,\n    pub edges: BTreeMap<String, AtlasBox>,\n    pub messages: BTreeMap<String, BTreeMap<String, AtlasBox>>,\n    pub tables: BTreeMap<String, AtlasBox>,\n    pub columns: BTreeMap<String, BTreeMap<String, AtlasBox>>,\n    pub indexes: BTreeMap<String, BTreeMap<String, AtlasBox>>,\n}"
    ],
    [
     "Issue",
     614,
     "/// A validation finding; `path` is `graph.nodes[3].files[0].path` style.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct Issue {\n    pub code: String,\n    pub path: String,\n    pub message: String,\n}"
    ]
   ],
   "paths.rs": [],
   "session.rs": [
    [
     "ReaderMode",
     22,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum ReaderMode {\n    /// Every file one under another.\n    #[default]\n    Stream,\n    /// One item at a time.\n    Single,\n}"
    ],
    [
     "LayoutMode",
     33,
     "/// Split or unified as the user chose it; `Auto` picks per window width.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum LayoutMode {\n    Auto,\n    #[default]\n    Split,\n    Unified,\n}"
    ],
    [
     "ReadingPlace",
     43,
     "/// Where the reviewer was, by file key and line rather than index, so it survives a reload.\n#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct ReadingPlace {\n    pub file: String,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub line: Option<u32>,\n    pub side: Side,\n    pub scroll: f32,\n    pub reader: ReaderMode,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub filter: Option<String>,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub chapter: Option<String>,\n}"
    ],
    [
     "AcceptedGroup",
     59,
     "/// A group marked viewed without reading, with the reason logged for the review record.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct AcceptedGroup {\n    pub group: Group,\n    pub files: Vec<String>,\n    pub reason: String,\n    pub at: String,\n    #[serde(skip_serializing_if = \"std::ops::Not::not\")]\n    pub undone: bool,\n}"
    ],
    [
     "Verdict",
     70,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum Verdict {\n    Approve,\n    RequestChanges,\n    #[default]\n    Comment,\n}"
    ],
    [
     "ThreadOutcome",
     80,
     "/// A thread's outcome at the end of a round.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct ThreadOutcome {\n    pub thread: String,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub disposition: Option<Disposition>,\n    pub state: ThreadState,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub dismiss_reason: Option<DismissReason>,\n}"
    ],
    [
     "ReviewRound",
     92,
     "/// One Finish review: what was decided against which shas.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct ReviewRound {\n    pub n: u32,\n    pub at: String,\n    pub verdict: Verdict,\n    pub summary: String,\n    pub shas: Vec<SessionRepo>,\n    pub viewed: Vec<ViewedRecord>,\n    pub dispositions: Vec<ThreadOutcome>,\n    pub questions_open: Vec<String>,\n    pub drafts_unsent: usize,\n    pub accepted: Vec<AcceptedGroup>,\n}"
    ],
    [
     "PresenceState",
     107,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum PresenceState {\n    #[default]\n    Offline,\n    Idle,\n    Working,\n    Blocked,\n    Done,\n    Failed,\n}"
    ],
    [
     "Presence",
     133,
     "/// What the attached agent last said it was doing.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct Presence {\n    pub state: PresenceState,\n    /// The thread or file it is working on.\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub on: Option<String>,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub reason: Option<String>,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub seen_at: Option<String>,\n}"
    ],
    [
     "SessionUi",
     147,
     "/// Per-session layout the user chose.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct SessionUi {\n    pub reader: ReaderMode,\n    pub list_open: bool,\n    pub zoomed: bool,\n    pub brief_folded: bool,\n}"
    ],
    [
     "SessionRepo",
     167,
     "#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct SessionRepo {\n    pub id: String,\n    pub repository_id: String,\n    pub base: String,\n    pub target: String,\n}"
    ],
    [
     "MutationReceipt",
     175,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\npub struct MutationReceipt {\n    pub key: String,\n    pub fingerprint: String,\n    pub response: String,\n    #[serde(skip)]\n    pub pending: bool,\n}"
    ],
    [
     "Session",
     185,
     "#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct Session {\n    #[serde(skip_serializing_if = \"VecDeque::is_empty\")]\n    pub receipts: VecDeque<MutationReceipt>,\n    pub id: String,\n    pub repos: Vec<SessionRepo>,\n    pub threads: Vec<Thread>,\n    pub viewed: Vec<ViewedRecord>,\n    pub drafts: Vec<Draft>,\n    pub overview: Option<OverviewDocument>,\n    pub self_repo: Option<String>,\n    pub links: BTreeMap<String, String>,\n    pub overview_version: u64,\n    /// Bumped on every change, so readers can tell what they last saw.\n    pub version: u64,\n    /// Bumped only when threads change: the `version` of difit's comment routes, so a viewed mark\n    /// between a client's read and write doesn't turn its replace into a merge.\n    pub comments_version: u64,\n    /// Agent notes; never part of comment readback.\n    pub notes: Vec<Note>,\n    pub notes_version: u64,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub brief: Option<BriefDoc>,\n    #[serde(skip_serializing_if = \"is_default\")]\n    pub brief_version: u64,\n    #[serde(skip_serializing_if = \"Vec::is_empty\")]\n    pub rounds: Vec<ReviewRound>,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub place: Option<ReadingPlace>,\n    #[serde(skip_serializing_if = \"Vec::is_empty\")]\n    pub accepted: Vec<AcceptedGroup>,\n    #[serde(skip_serializing_if = \"is_default\")]\n    pub ui: SessionUi,\n    /// The agent's presence as last seen; persisted so a reopened window can say when.\n    #[serde(skip_serializing_if = \"is_default\")]\n    pub presence: Presence,\n    /// Verify by hand items the reviewer ticked, by their text.\n    #[serde(skip_serializing_if = \"Vec::is_empty\")]\n    pub verified: Vec<String>,\n    /// The reviewer's edits to the Verify checklist and how its card was left.\n    #[serde(skip_serializing_if = \"is_default\")]\n    pub verify: crate::verify::VerifyList,\n}"
    ],
    [
     "Copied",
     230,
     "/// What [`Session::copy_from`] found different.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct Copied {\n    pub threads: bool,\n    pub drafts: bool,\n    pub notes: bool,\n}"
    ],
    [
     "UiRequest",
     340,
     "/// Something another thread asks the open window to do.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub enum UiRequest {\n    /// Show `path` (`<repo>/<path>` in multi-repo sessions), at `line` of `side` when given.\n    Goto {\n        path: String,\n        line: Option<u32>,\n        side: Side,\n    },\n    GotoThread(String),\n    /// Reload the diff, keeping the reading place.\n    Reload,\n    /// Save and close the window, as WM_CLOSE does.\n    Close,\n    /// Spotlight `lines` of `path` in the reader; `step` is `(i, n)` when a tour drives it.\n    Highlight {\n        path: String,\n        lines: (u32, u32),\n        side: Side,\n        caption: Option<String>,\n        step: Option<(u32, u32)>,\n    },\n    Focus,\n}"
    ],
    [
     "EventKind",
     365,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum EventKind {\n    #[default]\n    Thread,\n    Reply,\n    Disposition,\n    State,\n    Viewed,\n    Ask,\n    Answer,\n    Submitted,\n    Reload,\n    Presence,\n    Brief,\n    Notes,\n    Overview,\n    /// An attached agent has had a while and set no brief.\n    #[serde(rename = \"brief-missing\")]\n    BriefMissing,\n}"
    ],
    [
     "Event",
     388,
     "/// One typed change, for `/api/events` readers that want deltas instead of a dump.\n#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Event {\n    /// Assigned by [`Shared::push_event`]; strictly increasing from 1.\n    #[serde(default)]\n    pub seq: u64,\n    #[serde(default)]\n    pub at: String,\n    pub kind: EventKind,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub author: Option<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub thread: Option<String>,\n    #[serde(default, skip_serializing_if = \"serde_json::Value::is_null\")]\n    pub data: serde_json::Value,\n}"
    ],
    [
     "UiState",
     409,
     "/// What the window shows, published for `GET /api/state`.\n#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct UiState {\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub file: Option<String>,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub line: Option<u32>,\n    pub side: Side,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub selection: Option<(u32, u32)>,\n    pub mode: LayoutMode,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub filter: Option<String>,\n    pub zoomed: bool,\n    pub reader: ReaderMode,\n}"
    ],
    [
     "AskCounts",
     426,
     "/// Questions the answering runtime is working on, for `health` and `/api/state`.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\npub struct AskCounts {\n    pub running: usize,\n    pub queued: usize,\n}"
    ],
    [
     "EventRing",
     432,
     "#[derive(Default)]\nstruct EventRing {\n    seq: u64,\n    buf: VecDeque<Event>,\n}"
    ],
    [
     "EventBatch",
     438,
     "/// One read of the ring. The head includes events excluded by the filter.\npub struct EventBatch {\n    pub head: u64,\n    pub gap: bool,\n    pub events: Vec<Event>,\n}"
    ],
    [
     "RepoFiles",
     463,
     "/// One repo's diff as the window loaded it: repo-relative paths. Kept in memory, never saved.\n#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct RepoFiles {\n    pub id: String,\n    pub files: Vec<String>,\n    pub generated: Vec<String>,\n    pub formatting_only: Vec<String>,\n}"
    ],
    [
     "Shared",
     474,
     "/// The session behind a mutex plus a hook that wakes the UI after another thread changes it.\n#[derive(Default)]\npub struct Shared {\n    pub session: Mutex<Session>,\n    wake: Mutex<Option<Wake>>,\n    requests: Mutex<Vec<UiRequest>>,\n    changed: Condvar,\n    diff: Mutex<Option<Vec<RepoFiles>>>,\n    events: Mutex<EventRing>,\n    event_added: Condvar,\n    excerpt_source: Mutex<Option<ExcerptSource>>,\n    brief_check: Mutex<Option<BriefCheck>>,\n    ui_state: Mutex<UiState>,\n    triage: Mutex<Option<serde_json::Value>>,\n    asks: Mutex<AskCounts>,\n    stale: std::sync::atomic::AtomicBool,\n}"
    ]
   ],
   "tags.rs": [
    [
     "FileTag",
     10,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum FileTag {\n    MustReview,\n    Review,\n    Skim,\n    FormattingOnly,\n    Generated,\n    Ignored,\n    Uncovered,\n}"
    ],
    [
     "Group",
     82,
     "/// Where triage puts a file. The first three are real changes ranked by risk; the rest are groups\n/// a reviewer can accept without reading.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum Group {\n    Must,\n    #[default]\n    Review,\n    Skim,\n    Tests,\n    Moves,\n    FormattingOnly,\n    Generated,\n    Lockfile,\n    Huge,\n    Binary,\n    Ignored,\n}"
    ],
    [
     "Reason",
     158,
     "/// Why a file is in its group. `trusted` reasons come from a rule over the diff itself\n/// (`-w` empty, a path rule); untrusted ones are heuristics or the agent's word.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Reason {\n    pub group: Group,\n    pub trusted: bool,\n    pub text: String,\n}"
    ],
    [
     "Item",
     166,
     "#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Item {\n    /// `<repo>/<path>` in multi-repo sessions, else the path.\n    pub key: String,\n    pub group: Group,\n    pub reason: Reason,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub risk: Option<RiskLevel>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub why: Option<String>,\n    /// A formatting change with one real line, which keeps the file out of FormattingOnly.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub real_line: Option<u32>,\n    /// Test ↔ subject key.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub pair: Option<String>,\n    /// Old key and the number of edited lines.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub moved_from: Option<(String, u32)>,\n}"
    ],
    [
     "Shape",
     189,
     "/// The shape of a change, which picks the reader mode and list state on first open.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum Shape {\n    Tiny,\n    #[default]\n    Dense,\n    SparseHuge,\n    GeneratedHuge,\n    Iterative,\n}"
    ]
   ],
   "verify.rs": [
    [
     "VerifyEdit",
     52,
     "/// A Brief item the reviewer reworded.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct VerifyEdit {\n    /// The Brief's text.\n    pub from: String,\n    pub text: String,\n}"
    ],
    [
     "VerifyList",
     61,
     "/// The reviewer's side of the checklist, saved in the session.\n#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct VerifyList {\n    /// Expanded; the card starts folded to its header.\n    #[serde(skip_serializing_if = \"std::ops::Not::not\")]\n    pub open: bool,\n    /// The card's top-left in window points; `None` keeps it at the reader's bottom left.\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub at: Option<[f32; 2]>,\n    #[serde(skip_serializing_if = \"Vec::is_empty\")]\n    pub edited: Vec<VerifyEdit>,\n    /// Brief items the reviewer removed, by the Brief's text.\n    #[serde(skip_serializing_if = \"Vec::is_empty\")]\n    pub removed: Vec<String>,\n    #[serde(skip_serializing_if = \"Vec::is_empty\")]\n    pub added: Vec<String>,\n}"
    ],
    [
     "ItemSource",
     79,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum ItemSource {\n    Brief,\n    Edited,\n    Added,\n}"
    ],
    [
     "ItemRef",
     87,
     "/// Which entry an item comes from, for editing or removing it.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub enum ItemRef {\n    /// A Brief item, by the Brief's text (reworded or not).\n    Brief(String),\n    /// The reviewer's own item, by its place in `added`.\n    Added(usize),\n}"
    ],
    [
     "VerifyItem",
     95,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct VerifyItem {\n    pub text: String,\n    pub source: ItemSource,\n    pub of: ItemRef,\n}"
    ],
    [
     "VerifyRefusal",
     177,
     "/// Why a checklist change was refused.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum VerifyRefusal {\n    Empty,\n    Duplicate,\n    Missing,\n}"
    ]
   ]
  }
 },
 "rain-git": {
  "root": "crates/rain-git",
  "deps": [
   "memchr",
   "notify",
   "rain-core",
   "regex",
   "sha2"
  ],
  "modules": {
   "cmd.rs": [
    [
     "Streaming",
     101,
     "/// A running git whose stdout is read by the caller while stdin and stderr are served on\n/// threads, so neither pipe can fill up and stall it.\npub(crate) struct Streaming {\n    child: Child,\n    args: String,\n    stderr: Option<JoinHandle<Vec<u8>>>,\n    stdin: Option<JoinHandle<()>>,\n}"
    ]
   ],
   "error.rs": [
    [
     "GitError",
     5,
     "#[derive(Debug)]\npub enum GitError {\n    /// The `git` executable could not be started.\n    GitNotFound(std::io::Error),\n    NotARepo {\n        dir: PathBuf,\n        stderr: String,\n    },\n    BadRef {\n        rev: String,\n        stderr: String,\n    },\n    Exited {\n        args: String,\n        code: Option<i32>,\n        stderr: String,\n    },\n    Io(std::io::Error),\n    /// A path that would escape the repository.\n    BadPath(String),\n}"
    ]
   ],
   "generated.rs": [],
   "lib.rs": [],
   "parse.rs": [
    [
     "FileMeta",
     13,
     "/// What the patch says about a file beyond [`FileDiff`].\n#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct FileMeta {\n    /// `similarity index N%` of a rename or copy.\n    pub similarity: Option<u8>,\n    pub old_mode: Option<String>,\n    pub new_mode: Option<String>,\n}"
    ],
    [
     "Patch",
     21,
     "#[derive(Debug, Default)]\npub struct Patch {\n    pub files: Vec<FileDiff>,\n    /// Parallel to `files`.\n    pub meta: Vec<FileMeta>,\n    /// Under `-w`: paths whose every change was whitespace (they stay in `files` with no hunks).\n    pub formatting_only: Vec<String>,\n}"
    ],
    [
     "Cur",
     75,
     "struct Cur {\n    b: FileDiffBuilder,\n    old_path: Option<String>,\n    new_path: Option<String>,\n    status: Option<FileStatus>,\n    meta: FileMeta,\n    unavailable: bool,\n    binary: bool,\n}"
    ],
    [
     "HunkState",
     85,
     "struct HunkState {\n    first_line: u32,\n    old: u32,\n    new: u32,\n    old_left: u32,\n    new_left: u32,\n}"
    ],
    [
     "Parser",
     93,
     "struct Parser {\n    repo: u16,\n    out: Patch,\n    cur: Option<Cur>,\n    /// In a `diff --git` section, before its first hunk.\n    in_header: bool,\n    hunk: Option<HunkState>,\n    /// A `---` line, then a `+++` line, held until an `@@` line confirms a plain file header.\n    pending: Vec<String>,\n}"
    ]
   ],
   "repo.rs": [
    [
     "TargetKind",
     17,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum TargetKind {\n    Commit,\n    /// `.` / `WORKTREE`: all uncommitted changes against the base.\n    WorkingTree,\n    /// `working`: unstaged changes (working tree against the index).\n    Unstaged,\n    /// `staged`: the index against the base.\n    Staged,\n}"
    ],
    [
     "Resolved",
     40,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Resolved {\n    /// Full commit id of the base (the merge base when one was used).\n    pub base: String,\n    /// Full commit id, or the special target as given (`.`, `working`, `staged`, `WORKTREE`).\n    pub target: String,\n    pub merge_base_used: bool,\n    pub working_tree: bool,\n    pub kind: TargetKind,\n}"
    ],
    [
     "DiffOpts",
     71,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct DiffOpts {\n    pub ignore_whitespace: bool,\n    pub include_untracked: bool,\n    pub context: u32,\n    /// Concurrent `git diff` processes over disjoint path groups; 0 = one per core (max 8),\n    /// 1 = a single process.\n    pub jobs: usize,\n}"
    ],
    [
     "Listed",
     236,
     "/// One changed path from `--name-status`: its status letter and one path (two for a rename or copy).\nstruct Listed {\n    status: u8,\n    /// The `097` of `R097`.\n    score: Option<u8>,\n    paths: Vec<String>,\n}"
    ],
    [
     "NameStatus",
     269,
     "/// One changed path as `git diff --name-status` lists it: enough to paint a file list before the\n/// patch is read.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct NameStatus {\n    pub status: FileStatus,\n    pub path: String,\n    pub old_path: Option<String>,\n    /// Rename or copy similarity in percent.\n    pub similarity: Option<u8>,\n}"
    ],
    [
     "Moved",
     331,
     "/// What a commit target points at now, against the commit the window loaded.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Moved {\n    pub from: String,\n    pub to: String,\n    /// Commits on `to` that `from` lacks; `None` when history was rewritten.\n    pub commits: Option<u32>,\n    /// The branch checked out (`HEAD` targets) or the target as given.\n    pub branch: String,\n}"
    ]
   ],
   "watch.rs": [
    [
     "GitWatch",
     26,
     "/// A running watch; dropping it stops the watcher and its thread.\npub struct GitWatch {\n    watcher: Option<RecommendedWatcher>,\n    paused: Arc<AtomicBool>,\n    stop: Arc<AtomicBool>,\n    thread: Option<JoinHandle<()>>,\n}"
    ]
   ]
  }
 },
 "rain-diffview": {
  "root": "crates/rain-diffview",
  "deps": [
   "blake3",
   "rain-core",
   "rune",
   "rune-kit",
   "unicode-segmentation"
  ],
  "modules": {
   "lex.rs": [
    [
     "ChunkText",
     50,
     "/// The text of one chunk: a line per line number, empty where the diff holds none.\npub(crate) struct ChunkText {\n    text: String,\n    /// Byte offset of each line in the text, and one past the last.\n    starts: Vec<u32>,\n    /// The lines the diff holds, as runs of line indexes: the lexer starts fresh on each.\n    runs: Vec<Range<u32>>,\n}"
    ],
    [
     "Chunk",
     123,
     "/// Highlights of [`CHUNK`] lines of one side, by line number.\npub(crate) struct Chunk {\n    starts: Vec<u32>,\n    hl: Vec<Highlight>,\n    leads: bool,\n    /// The state it was lexed from and the one it ends in.\n    from: Carry,\n    pub(crate) end: Carry,\n}"
    ],
    [
     "Held",
     132,
     "pub(crate) struct Held {\n    pub(crate) chunk: Chunk,\n    /// Nonzero once its colours changed after rows could have drawn them.\n    pub(crate) rev: Cell<u32>,\n    /// Lexed from a state the chunk before it no longer ends in.\n    pub(crate) stale: Cell<bool>,\n}"
    ],
    [
     "ChunkCache",
     171,
     "/// Highlighted chunks, oldest evicted first once [`CHUNK_CAP`] are held.\n#[derive(Default)]\npub(crate) struct ChunkCache {\n    map: HashMap<ChunkKey, Rc<Held>>,\n    order: VecDeque<ChunkKey>,\n}"
    ],
    [
     "Job",
     203,
     "/// Consecutive chunks of one side of a file for the worker, the first lexed from `from`.\nstruct Job {\n    epoch: u64,\n    first: ChunkKey,\n    lang: Option<String>,\n    texts: Vec<ChunkText>,\n    from: Carry,\n    lexer: Arc<dyn Lexer>,\n}"
    ],
    [
     "Lexed",
     212,
     "pub(crate) struct Lexed {\n    epoch: u64,\n    pub(crate) first: ChunkKey,\n    pub(crate) chunks: Vec<Chunk>,\n}"
    ],
    [
     "Queue",
     219,
     "#[derive(Default)]\nstruct Queue {\n    jobs: VecDeque<Job>,\n    running: bool,\n}"
    ],
    [
     "Worker",
     230,
     "/// Lexes a slow language's chunks off the caller's thread, the newest job first, on a thread\n/// that lives while there are jobs. The caller draws a chunk plain until [`Worker::done`] has it.\npub(crate) struct Worker {\n    wake: Wake,\n    queue: Arc<Mutex<Queue>>,\n    tx: Sender<Lexed>,\n    rx: Receiver<Lexed>,\n    /// Changes when the files or the lexer do, so a result from before is dropped.\n    epoch: u64,\n    /// Chunks in a job that is not back yet.\n    asked: RefCell<HashSet<ChunkKey>>,\n    /// Chunks that start from one in `asked`, to ask for once it is back.\n    waiting: RefCell<VecDeque<ChunkKey>>,\n}"
    ]
   ],
   "lib.rs": [],
   "model.rs": [
    [
     "LineIndex",
     59,
     "/// Each line's byte range in a whole text, without its line break.\n#[derive(Debug, Default)]\npub(crate) struct LineIndex {\n    pub text: Arc<str>,\n    pub columns: u32,\n    lines: Vec<(u32, u32)>,\n}"
    ],
    [
     "Block",
     99,
     "/// A run of removed lines `d0..a0` followed by the added lines `a0..e` (indexes into\n/// [`FileDiff::lines`]); either run may be empty.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub(crate) struct Block {\n    pub(crate) d0: u32,\n    pub(crate) a0: u32,\n    pub(crate) e: u32,\n    /// Its lines pair by likeness (see [`crate::pairing`]), not in order.\n    pub(crate) by_text: bool,\n    /// Both runs are the same code laid out differently (see [`rain_core::formatting`]).\n    pub(crate) quiet: bool,\n}"
    ]
   ],
   "motion.rs": [
    [
     "Pos",
     16,
     "/// A place in a line: `byte == text.len()` is past its end, where Vim's motions pass through.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub(crate) struct Pos<L> {\n    pub line: L,\n    pub byte: usize,\n}"
    ]
   ],
   "myers.rs": [
    [
     "Op",
     9,
     "/// One run of an edit script, in order: `Equal` advances both sides, `Delete` the old side\n/// and `Insert` the new side.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Op {\n    Equal { old: usize, new: usize, len: usize },\n    Delete { old: usize, len: usize },\n    Insert { new: usize, len: usize },\n}"
    ],
    [
     "Vs",
     35,
     "/// The furthest-reaching x per diagonal (`x - y`), forward and backward, indexed from `-off`.\nstruct Vs {\n    f: Vec<isize>,\n    b: Vec<isize>,\n    off: isize,\n}"
    ]
   ],
   "pairing.rs": [
    [
     "Pairing",
     37,
     "/// A file's change blocks, and the pairs of those not paired in order.\n#[derive(Debug, Default)]\npub(crate) struct Pairing {\n    pub(crate) blocks: Vec<Block>,\n    /// `(removed, added)` line indexes of every block paired by text, ascending on both sides.\n    matched: Vec<(u32, u32)>,\n}"
    ],
    [
     "Bag",
     93,
     "/// A line as a sorted bag of its words and marks, each hashed, with its weight.\n#[derive(Default)]\nstruct Bag {\n    tokens: Vec<(u64, u32)>,\n    weight: u32,\n}"
    ],
    [
     "Scratch",
     151,
     "#[derive(Default)]\nstruct Scratch {\n    removed: Vec<Bag>,\n    added: Vec<Bag>,\n    like: Vec<u16>,\n    best: Vec<u32>,\n}"
    ]
   ],
   "state/caret.rs": [
    [
     "Caret",
     14,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Caret {\n    Left,\n    Right,\n    Up,\n    Down,\n    WordLeft,\n    WordRight,\n    /// The first non-blank, then column 0.\n    Home,\n    End,\n    FileStart,\n    FileEnd,\n    PageUp,\n    PageDown,\n}"
    ]
   ],
   "state/vim.rs": [
    [
     "VimKey",
     21,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum VimKey {\n    /// A typed character; letters typed with Shift arrive upper case.\n    Char(char),\n    HalfDown,\n    HalfUp,\n    Escape,\n}"
    ],
    [
     "Vim",
     64,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Vim {\n    /// Not a Vim key here: the app's keymap takes it.\n    Pass,\n    Done,\n    /// The key only waits for the next: nothing on screen changed, so no view need run.\n    Wait,\n    /// Copy this: `y` in visual mode, `yy`.\n    Yank(String),\n    /// `c` or `?` in visual mode: the selection is now the diff's span or line selection.\n    Comment,\n    Ask,\n}"
    ],
    [
     "Visual",
     79,
     "/// Visual mode's fixed end; the cursor is the other, unless `end` holds it.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Visual {\n    /// `V`: whole lines.\n    pub line: bool,\n    pub file: usize,\n    pub at: LineRef,\n    pub byte: usize,\n    pub end: Option<(LineRef, usize)>,\n}"
    ],
    [
     "Want",
     90,
     "/// The column `j` and `k` aim for: the cursor's own until a vertical move asks (`Here`).\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub(crate) enum Want {\n    #[default]\n    Here,\n    Col(u32),\n    End,\n}"
    ],
    [
     "Op",
     108,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\nenum Op {\n    #[default]\n    None,\n    G,\n    Y,\n    Find {\n        forward: bool,\n        till: bool,\n    },\n}"
    ],
    [
     "Pending",
     120,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub(crate) struct Pending {\n    count: u32,\n    op: Op,\n}"
    ],
    [
     "VisualSpan",
     128,
     "/// Visual mode's extent in row order: first and last rows, the first's start byte and the\n/// last's end byte (exclusive), and the side its text is read from.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub(crate) struct VisualSpan {\n    pub line: bool,\n    pub side: Side,\n    pub rows: (u32, u32),\n    pub start: usize,\n    pub end: usize,\n}"
    ],
    [
     "FileLines",
     149,
     "/// One file's lines in row order, each on the side the cursor takes there.\npub(super) struct FileLines<'a> {\n    pub(super) st: &'a DiffState,\n    pub(super) f: usize,\n    pub(super) prefer: Side,\n}"
    ]
   ],
   "state.rs": [
    [
     "DiffMode",
     31,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub enum DiffMode {\n    #[default]\n    Unified,\n    Split,\n}"
    ],
    [
     "LineRef",
     38,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub struct LineRef {\n    pub side: Side,\n    /// 1-based.\n    pub line: u32,\n}"
    ],
    [
     "LineRange",
     53,
     "/// Selected lines of one file, from where the selection started to where it ends (either way\n/// round), as a click, shift-click or drag down the line numbers makes them.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub struct LineRange {\n    pub file: usize,\n    pub start: LineRef,\n    pub end: LineRef,\n}"
    ],
    [
     "SpanSelection",
     83,
     "/// Text selected across the code of one side of one file, by line and 0-based char column\n/// (`end_col` exclusive), with the text as copying takes it.\n#[derive(Clone, Debug, PartialEq, Eq, Hash)]\npub struct SpanSelection {\n    pub file: usize,\n    pub side: Side,\n    pub start_line: u32,\n    pub start_col: u32,\n    pub end_line: u32,\n    pub end_col: u32,\n    pub text: String,\n}"
    ],
    [
     "Annotation",
     109,
     "/// A widget the app shows under the last line of its anchor, such as a review thread or a\n/// composer. A range or span anchor also marks its lines in the gutter, and a span tints its\n/// text. The app builds the widget from `id` (see [`DiffView::annotation`](super::DiffView::annotation)).\n#[derive(Clone, Debug, PartialEq, Eq, Hash)]\npub struct Annotation {\n    pub file: usize,\n    pub anchor: Anchor,\n    pub id: String,\n}"
    ],
    [
     "Expand",
     142,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Expand {\n    Up,\n    Down,\n    All,\n}"
    ],
    [
     "Layout",
     151,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Layout {\n    /// One column across the whole width: every file in unified mode, and in split mode a file\n    /// with one side only (added, deleted, binary, rename-only, contents unavailable) or every\n    /// file while the view is too narrow for two sides.\n    Single,\n    Split,\n}"
    ],
    [
     "Draw",
     162,
     "/// How a drawn file lays out its gutter: both numbers in one column, one side's number only\n/// (a one-sided file in split mode), or two halves.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub(crate) enum Draw {\n    Unified,\n    One(Side),\n    Split,\n}"
    ],
    [
     "Spot",
     171,
     "/// A range of lines the reader is pointed at (a tour step, an agent's highlight): the rest of the\n/// diff dims and one outline sits around it.\n#[derive(Clone, Debug, PartialEq, Eq, Hash)]\npub struct Spot {\n    pub file: usize,\n    pub side: Side,\n    /// First and last line, inclusive.\n    pub lines: (u32, u32),\n    pub caption: Option<String>,\n    /// Step `i` of `n`, 1-based.\n    pub step: Option<(u32, u32)>,\n}"
    ],
    [
     "Align",
     182,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub enum Align {\n    Top,\n    /// A fifth of the way down: inside the upper third, with the lines before it in view.\n    #[default]\n    Third,\n    Center,\n}"
    ],
    [
     "Metrics",
     192,
     "/// Row heights in points. Lines are fixed unless they wrap or carry annotations.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Metrics {\n    pub line: f32,\n    pub header: f32,\n    pub gap: f32,\n    pub note: f32,\n}"
    ],
    [
     "Moved",
     258,
     "/// A changed line that is part of a moved block (see [`rain_core::moves`]).\n#[derive(Clone, Copy, Debug)]\npub struct Moved<'a> {\n    pub of: &'a Move,\n    pub line: MovedLine,\n    pub removed: bool,\n    pub first: bool,\n}"
    ],
    [
     "Row",
     267,
     "/// One row of the virtual list. `i`, `del` and `add` index [`FileDiff::lines`].\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub(crate) enum Row {\n    /// A file's header.\n    File(u32),\n    /// A file with no lines to show: binary, or only renamed or re-moded.\n    Note(u32),\n    /// The unchanged range before hunk `gap` (the last one: after the last hunk), with its\n    /// expand buttons and the hunk's header.\n    Gap { f: u32, gap: u32 },\n    /// An unchanged line revealed from a range, by its old and new numbers.\n    Ctx { f: u32, old: u32, new: u32 },\n    /// One line. In split mode, one without a partner on the other side.\n    Line { f: u32, i: u32 },\n    /// Split mode: removed line `del` beside added line `add`.\n    Pair { f: u32, del: u32, add: u32 },\n}"
    ],
    [
     "Opened",
     315,
     "/// What of a file shows beyond its hunks, to carry to another diff over the same file.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Opened {\n    /// Every unchanged range open, now or once the whole texts arrive.\n    pub whole: bool,\n    /// Lines revealed at the top and bottom of each unchanged range.\n    pub revealed: Vec<(u32, u32)>,\n}"
    ],
    [
     "FileUi",
     323,
     "#[derive(Clone, Debug, Default)]\nstruct FileUi {\n    collapsed: bool,\n    whole: bool,\n    /// Lines revealed at the top and bottom of each unchanged range (`hunks.len() + 1` of them).\n    revealed: Vec<(u32, u32)>,\n}"
    ],
    [
     "Gap",
     333,
     "/// An unchanged range before a hunk: its first old and new line numbers and its length (`None`\n/// when unknown: after the last hunk without the whole text).\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub(crate) struct Gap {\n    pub(crate) old: u32,\n    pub(crate) new: u32,\n    pub(crate) len: Option<u32>,\n}"
    ],
    [
     "LineRun",
     341,
     "/// Consecutive side numbers that also occupy consecutive patch records.\n#[derive(Debug)]\nstruct LineRun {\n    first: u32,\n    last: u32,\n    start: u32,\n}"
    ],
    [
     "SideIndex",
     348,
     "#[derive(Debug)]\nenum SideIndex {\n    Runs(Vec<LineRun>),\n    Dense(Vec<u32>),\n}"
    ],
    [
     "FileIdx",
     422,
     "#[derive(Debug, Default)]\nstruct FileIdx {\n    side: [SideIndex; 2],\n    pairing: Pairing,\n    gaps: Vec<Gap>,\n    texts: [Option<Arc<LineIndex>>; 2],\n    digits: u32,\n    /// Offset of this file's gaps in `gap_rows` and hunks in `hunk_line_rows`.\n    gap_base: u32,\n    hunk_base: u32,\n}"
    ],
    [
     "MeasuredRows",
     439,
     "#[derive(Default)]\nstruct MeasuredRows {\n    revision: (u64, [u32; 4]),\n    tall: HashSet<Row>,\n    extra: Vec<f32>,\n}"
    ],
    [
     "PreparedTexts",
     462,
     "/// Immutable whole texts and their line indexes. Build these on the reader thread.\n#[derive(Clone, Debug, Default)]\npub struct PreparedTexts([Option<Arc<LineIndex>>; 2]);"
    ],
    [
     "Landed",
     476,
     "/// What a batch of whole texts changed: any file at all, and the file an expansion waits for.\n#[derive(Default)]\nstruct Landed {\n    first: Option<usize>,\n    expand: bool,\n}"
    ],
    [
     "Place",
     494,
     "/// Where a row sits, independent of mode and expansion: used to keep the reader's place.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\nenum Place {\n    File(usize),\n    Line(usize, Side, u32),\n}"
    ],
    [
     "DiffState",
     501,
     "/// A diff and everything about how it is shown: the app keeps one in its state and\n/// [`DiffView`](super::DiffView) draws it.\npub struct DiffState {\n    /// Shared so a second view over some of the files (a chapter) doesn't copy their text.\n    files: Vec<Arc<FileDiff>>,\n    idx: Vec<FileIdx>,\n    ui: Vec<FileUi>,\n    repo_ids: Vec<String>,\n    /// The moved blocks of the diff these files are from, and each file's index there.\n    moves: Option<(Arc<Moves>, Vec<u32>)>,\n    mode: DiffMode,\n    wrap: bool,\n    annotations: Vec<Annotation>,\n    by_line: HashMap<(u32, Side, u32), Vec<u32>>,\n    spans_by_file: HashMap<u32, Vec<u32>>,\n    selection: Option<LineRange>,\n    selecting: bool,\n    selection_at_press: Option<LineRange>,\n    /// The press was on the one selected line: it clears the selection unless it drags.\n    unselect: bool,\n    shift: bool,\n    span: Option<SpanSelection>,\n    cursor: Option<(usize, LineRef)>,\n    /// The cursor's byte in its line, kept on a grapheme's start as the line is read.\n    col: usize,\n    /// The pointer over a line's code, for a click to put the cursor under it.\n    pub(crate) pointer: [f32; 2],\n    /// The column `j` and `k` aim for (Vim's curswant).\n    want: Want,\n    /// A count or the first key of `gg`, `yy`, `f{c}`.\n    pending: Pending,\n    /// The last `f` `t` (char, forward, till), for `;` and `,`.\n    last_find: Option<(char, bool, bool)>,\n    visual: Option<Visual>,\n    /// Visual mode was started by Shift and a cursor key: a plain cursor key ends it.\n    caret_visual: bool,\n    /// The scroll viewport's key, as the view last drew it.\n    scroll_key: RefCell<String>,\n    /// The side text selection copies, which follows the pointer.\n    copy_side: Side,\n    hovered: Vec<(Side, String)>,\n    /// The line under the pointer (its row key, and its side in split), whose `+` and `?` mount.\n    hover_line: Option<(String, Option<Side>)>,\n    highlighter: Highlighter,\n    /// Colours the code instead of `highlighter` when set.\n    lexer: Option<Arc<dyn Lexer>>,\n    chunks: RefCell<ChunkCache>,\n    /// Counts the chunks whose colours changed after rows could have drawn them.\n    recoloured: std::cell::Cell<u32>,\n    /// The `recoloured` count when the worker last dropped a chunk it was asked for: what a row\n    /// whose chunk is not held draws at, so the rows of a dropped chunk rebuild and ask again.\n    unheld: std::cell::Cell<u32>,\n    /// Lexes slow languages' chunks off this thread, when the window gave a way to wake it.\n    worker: Option<Worker>,\n    columns: u32,\n    pub(crate) rows: Vec<Row>,\n    file_rows: Vec<u32>,\n    /// Per file and gap, the first row of the unchanged range's rows (`NONE` when collapsed).\n    gap_rows: Vec<u32>,\n    hunk_line_rows: Vec<u32>,\n    /// Rows taller than a line (headers, notes, gap bars), ascending, each with the extra height\n    /// of it and every tall row before it.\n    tall_rows: Rc<Vec<(u32, f32, f32)>>,\n    measured: Rc<RefCell<MeasuredRows>>,\n    /// The rows hunk navigation stops at, ascending.\n    hunk_rows: Vec<u32>,\n    /// Bumped whenever the rows change, so built rows rebuild.\n    pub(crate) rev: u64,\n    /// How many of those only folded or opened a file: the other files' rows draw as before.\n    folds: u64,\n    /// Changes with the rows' keys, unique across states so a swapped-in state never matches.\n    pub(crate) keys_rev: u64,\n    /// Files were replaced since the last rebuild: the keys change even if the rows don't.\n    new_files: bool,\n    visible_rows: Range<usize>,\n    /// Viewport width and the rendered monospace advance for horizontal cursor reveal.\n    viewport: std::cell::Cell<(f32, f32)>,\n    visible: usize,\n    reported: Option<usize>,\n    nav: Option<u32>,\n    /// An expansion asked for before the file's whole texts arrived.\n    pending_expand: Option<(usize, usize, Expand)>,\n    /// Split draws unified while fewer columns than this fit each side (0: never).\n    min_split: u32,\n    /// Columns of code one split side has at the view's width, once the view reports it.\n    side_cols: Option<u32>,\n    spot: Option<Spot>,\n    /// Find's query (lowercased when ASCII) and its current hit `(file, line index)`, marked in\n    /// the code.\n    find: Option<(String, Option<(usize, u32)>)>,\n    /// Find's query as terms when it marks fuzzy matches, and the matcher they run on.\n    find_terms: Option<Query>,\n    find_matcher: RefCell<Matcher>,\n    find_scratch: RefCell<Vec<Range<usize>>>,\n    spot_rows: Option<(u32, u32)>,\n    /// Per file and hunk (by `hunk_base`), its stable id.\n    hunk_ids: Vec<u64>,\n    /// The viewport's vertical offset, height and horizontal offset, as the view last drew them.\n    scroll: Rc<std::cell::Cell<[f32; 3]>>,\n    /// The spot outline's shift with the scroll, set every scrolled frame without a commit.\n    pub(crate) spot_shift: rune::Live<[f32; 2]>,\n    m: Metrics,\n}"
    ],
    [
     "RowsOut",
     3037,
     "/// Rows written over the last layout's, noting whether any came out different.\nstruct RowsOut {\n    rows: Vec<Row>,\n    n: usize,\n    same: bool,\n}"
    ]
   ],
   "view.rs": [
    [
     "DiffColors",
     133,
     "/// A theme's colours for the diff, in place of tints derived from the kit.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct DiffColors {\n    pub add_line: Color,\n    pub del_line: Color,\n    pub add_word: Color,\n    pub del_word: Color,\n    /// The empty side of a split row.\n    pub filler: Color,\n    pub gap: Color,\n    pub header: Color,\n    pub between: Color,\n    pub hairline: Color,\n    pub cursor: Color,\n    /// An unchanged line under the cursor.\n    pub cursor_line: Color,\n    pub selection: Color,\n    /// The hover's `+` (comment) and `?` (ask) buttons, and the text on them.\n    pub comment: Color,\n    pub ask: Color,\n    pub on_button: Color,\n    /// Find's matches, and the current one.\n    pub find_hit: Color,\n    pub find_current: Color,\n    /// A moved block's label: its text and arrow, its pill and the pill's ring.\n    pub moved_text: Color,\n    pub moved_chip: Color,\n    pub moved_border: Color,\n}"
    ],
    [
     "ChangeFills",
     163,
     "/// Fills a theme gives added and removed lines in place of the kit-derived tints.\n#[derive(Clone, Copy, Debug, PartialEq)]\nstruct ChangeFills {\n    add: Color,\n    del: Color,\n}"
    ],
    [
     "DiffView",
     185,
     "/// Draws the [`DiffState`] an app keeps in its state: give it the state's accessors and build it\n/// in the view. It fills the height it's given and scrolls; Cmd-C, `j`/`k`, `n`/`p` and `]`/`[`\n/// work once the app routes keys to [`DiffState::key`].\n///\n/// ```ignore\n/// DiffView::new(|s: &App| &s.diff, |s: &mut App| &mut s.diff)\n///     .annotation(|s: &App, a: &Annotation| comment(s, &a.id))\n///     .on_comment(|s: &mut App, lines, _| s.compose(lines))\n///     .on_span_select(|s: &mut App, span, _| s.offer_comment(span))\n///     .on_visible_file(|s: &mut App, f| s.tree.reveal(f))\n///     .build(s, &k)\n/// ```\n#[allow(clippy::type_complexity)]\npub struct DiffView<S> {\n    get: Get<S>,\n    get_mut: GetMut<S>,\n    key: String,\n    calm: bool,\n    fills: Option<ChangeFills>,\n    colors: Option<DiffColors>,\n    annotation: Option<Rc<dyn Fn(&S, &Annotation) -> El>>,\n    gutter_mark: Option<Rc<dyn Fn(&S, &[&Annotation]) -> Option<El>>>,\n    header: Option<Rc<dyn Fn(&S, usize) -> El>>,\n    header_lead: Option<Rc<dyn Fn(&S, usize) -> Option<El>>>,\n    header_version: Option<Rc<dyn Fn(&S, usize) -> u64>>,\n    header_annotation: Option<Rc<dyn Fn(&S, usize) -> Option<El>>>,\n    on_select: Option<Rc<dyn Fn(&mut S, Option<LineRange>, &mut Tx)>>,\n    on_comment: Option<LinesFn<S>>,\n    on_ask: Option<LinesFn<S>>,\n    on_span_select: Option<Rc<dyn Fn(&mut S, Option<SpanSelection>, &mut Tx)>>,\n    on_visible_file: Option<Rc<dyn Fn(&mut S, usize)>>,\n    on_need_texts: Option<Rc<dyn Fn(&mut S, usize)>>,\n    on_moved: Option<Rc<dyn Fn(&mut S, usize, LineRef, &mut Tx)>>,\n    scroll_live: Option<Live<[f32; 4]>>,\n    on_scroll: Option<Rc<dyn Fn(ScrollPos)>>,\n    block: bool,\n    keep_span_on_clear: bool,\n    eager_actions: bool,\n}"
    ],
    [
     "Look",
     545,
     "/// Colours and type, from the kit's palette (or a theme's [`DiffColors`]) so themes restyle them.\nstruct Look {\n    m: Metrics,\n    font: TextStyle,\n    number: TextStyle,\n    label: TextStyle,\n    strong: TextStyle,\n    small: TextStyle,\n    small_sans: TextStyle,\n    chip: TextStyle,\n    adv: f32,\n    bg: Color,\n    text: Color,\n    muted: Color,\n    faint: Color,\n    border: Color,\n    header_bg: Color,\n    between_bg: Color,\n    hover: Color,\n    add: Tints,\n    del: Tints,\n    gap_bg: Color,\n    /// The wash of a line that moved as it was: neither the add's nor the remove's.\n    moved: Color,\n    /// A moved block's label: its text and arrow, its pill, the pill's ring and its hover.\n    chip_text: Color,\n    chip_bg: Color,\n    chip_border: Color,\n    chip_hover: Color,\n    empty_bg: Color,\n    cursor_line: Color,\n    selected: Color,\n    selection: Color,\n    accent: Color,\n    on_accent: Color,\n    comment: Color,\n    ask: Color,\n    range_bar: Color,\n    span_mark: Color,\n    find_hit: Color,\n    find_current: Color,\n    syntax: SyntaxTheme,\n    /// Changes when anything above does, for memoised rows.\n    version: u64,\n}"
    ],
    [
     "Tints",
     591,
     "#[derive(Clone, Copy)]\nstruct Tints {\n    line: Color,\n    word: Color,\n    sign: Color,\n    count: Color,\n}"
    ],
    [
     "Cell",
     752,
     "/// One side's line in a row: what a cell draws.\n#[derive(Clone)]\nstruct Cell<'a> {\n    /// Its index in the file's lines (none for unchanged lines between hunks).\n    idx: Option<u32>,\n    kind: LineKind,\n    old: Option<u32>,\n    new: Option<u32>,\n    /// The drawn part of the line, and the bytes after it that aren't drawn.\n    text: &'a str,\n    more: usize,\n    changes: Vec<Range<usize>>,\n    no_newline: bool,\n    /// A line of a formatting-only block: drawn without the change's wash.\n    quiet: bool,\n    moved: Option<Moved<'a>>,\n}"
    ],
    [
     "Marks",
     841,
     "/// What a row draws beyond its lines, for the memo version: the cursor, comment ranges over\n/// its lines and span marks.\n#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]\nstruct Marks {\n    cursor: bool,\n    /// The block's side and bytes, on the cursor's row.\n    block: Option<(Side, u32, u32)>,\n    /// Visual mode's side and bytes on this row (charwise).\n    vis: Option<(Side, u32, u32)>,\n    /// The viewport's height on the cursor's row, which sizes its margin box.\n    room: u32,\n    /// The viewport's width on the cursor's row while lines wrap, which places its block.\n    wide: u32,\n    range: [bool; 2],\n    spans: u64,\n}"
    ],
    [
     "View",
     870,
     "struct View<S> {\n    d: DiffView<S>,\n    look: Look,\n    /// Visual mode's extent, worked out once a build.\n    vis: Option<VisualSpan>,\n    /// The cursor's row and the selection's rows, worked out once a build.\n    cursor_row: Option<u32>,\n    selected: Option<(u32, u32)>,\n    row_key: std::cell::Cell<String>,\n}"
    ],
    [
     "MarkPaint",
     2231,
     "struct MarkPaint {\n    span: Color,\n    find: Color,\n    selection: Color,\n    text: Color,\n    bg: Color,\n}"
    ],
    [
     "LineMarks",
     2240,
     "/// Byte ranges of a line's code to mark: span comments, find hits, visual mode, the block.\nstruct LineMarks {\n    spans: Vec<Range<usize>>,\n    found: Vec<Range<usize>>,\n    vis: Option<Range<usize>>,\n    block: Option<Range<usize>>,\n}"
    ]
   ]
  }
 },
 "rain-syntax": {
  "root": "crates/rain-syntax",
  "deps": [
   "rune",
   "rune-kit",
   "syntect",
   "two-face"
  ],
  "modules": {
   "fast.rs": [],
   "lib.rs": [
    [
     "Palette",
     31,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Palette {\n    GithubDark,\n    GithubLight,\n    Everforest,\n    Gruvbox,\n}"
    ],
    [
     "Token",
     40,
     "/// A kind of token, each a colour of a [`Palette`].\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Token {\n    Comment,\n    String,\n    Number,\n    Keyword,\n    Type,\n    Function,\n    Variable,\n    Punctuation,\n    Tag,\n    Attribute,\n}"
    ],
    [
     "Mode",
     304,
     "/// How much a highlighter may spend per chunk.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Mode {\n    /// Rune lexers for supported diff languages, syntect for the rest. The diff view's default.\n    Fast,\n    /// syntect wherever it knows the language: richer scopes, ~50-180 µs a line.\n    Rich,\n}"
    ],
    [
     "Engine",
     312,
     "#[derive(Clone, Copy, Debug)]\npub enum Engine {\n    /// rune-kit's linear scanners for a language they know.\n    Builtin,\n    /// rune-kit's C# lexer ([`fast::csharp`]).\n    CSharp,\n    /// rune-kit's SCSS lexer ([`fast::scss`]).\n    Scss,\n    Syntect(&'static SyntaxReference),\n    None,\n}"
    ],
    [
     "Resume",
     390,
     "/// A syntect parse and highlight state at a line end.\n#[derive(Clone, PartialEq)]\nstruct Resume(ParseState, HighlightState);"
    ],
    [
     "Open",
     397,
     "enum Open {\n    /// The delimiter that puts a linear scanner back inside the comment or string it was in.\n    Scan(Box<str>),\n    Syntect(Resume),\n}"
    ],
    [
     "Carry",
     406,
     "/// What the end of some code left open (a block comment, a multi-line string, a template), for\n/// [`highlight_from`] to continue on the lines after it. The default is a fresh start.\n#[derive(Clone, Default)]\npub struct Carry(Option<Arc<Open>>);"
    ]
   ],
   "samples.rs": []
  }
 },
 "rain-comments": {
  "root": "crates/rain-comments",
  "deps": [
   "blake3",
   "rain-core",
   "rune",
   "rune-kit",
   "serde",
   "serde_json"
  ],
  "modules": {
   "clock.rs": [],
   "export.rs": [
    [
     "CommentsJson",
     32,
     "#[derive(Serialize)]\nstruct CommentsJson<'a> {\n    version: u64,\n    threads: Vec<&'a Thread>,\n}"
    ],
    [
     "Suggestion",
     306,
     "/// A ```` ```suggestion ```` block: its code and byte range in the body.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Suggestion {\n    pub code: String,\n    pub start: usize,\n    pub end: usize,\n}"
    ]
   ],
   "import.rs": [
    [
     "ImportResult",
     13,
     "#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct ImportResult {\n    /// Imports read (difit's `count`), whether or not they were new.\n    pub count: usize,\n    pub warnings: Vec<String>,\n    /// blake3 of the normalised imports, so a caller can tell a repeated import.\n    pub import_id: String,\n    pub changed: bool,\n}"
    ],
    [
     "BatchIndex",
     136,
     "#[derive(Default)]\nstruct BatchIndex {\n    ids: HashMap<String, usize>,\n    positions: HashMap<(String, Anchor), Vec<usize>>,\n}"
    ],
    [
     "PostResult",
     489,
     "#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct PostResult {\n    /// The client's base was stale.\n    pub merged: bool,\n    /// Threads whose posted state, kind or blocking flag differs from the stored copy, which is\n    /// newer and was kept.\n    pub conflicts: Vec<String>,\n}"
    ]
   ],
   "label.rs": [
    [
     "Kind",
     8,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Kind {\n    Issue,\n    Suggestion,\n    Question,\n    Nitpick,\n    Praise,\n    Note,\n    Todo,\n    Chore,\n}"
    ],
    [
     "Label",
     73,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Label<'a> {\n    /// The finding number (`F3`), when present.\n    pub finding: Option<&'a str>,\n    pub kind: Kind,\n    /// `(blocking)` → true, `(non-blocking)` → false, absent → None.\n    pub blocking: Option<bool>,\n    pub rest: &'a str,\n}"
    ]
   ],
   "lib.rs": [],
   "notes.rs": [
    [
     "NotesResult",
     15,
     "#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct NotesResult {\n    /// Notes read, whether or not they were new.\n    pub count: usize,\n    /// The id each input ended up under, in input order (an existing note's id for a duplicate).\n    pub ids: Vec<String>,\n    pub changed: bool,\n}"
    ],
    [
     "NotesJson",
     256,
     "#[derive(Serialize)]\n#[serde(rename_all = \"camelCase\")]\nstruct NotesJson<'a> {\n    notes_version: u64,\n    notes: Vec<&'a Note>,\n}"
    ]
   ],
   "ops.rs": [
    [
     "ThreadExtra",
     54,
     "/// What a new thread is beyond its anchor and first message.\n#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct ThreadExtra {\n    pub kind: Option<ThreadKind>,\n    pub blocking: Option<bool>,\n    pub target: Option<Target>,\n}"
    ],
    [
     "Pick",
     669,
     "enum Pick {\n    None,\n    One(Anchor),\n    Ambiguous,\n}"
    ],
    [
     "Spot",
     712,
     "/// Something anchored to code: a thread or a line note, as the ladder reads it.\nstruct Spot<'a> {\n    repo: &'a str,\n    path: &'a str,\n    anchor: Anchor,\n    snapshot: Option<&'a CodeSnapshot>,\n    commit: Option<&'a str>,\n    state: AnchorState,\n}"
    ],
    [
     "Step",
     722,
     "#[derive(Debug, PartialEq)]\nenum Step {\n    Keep,\n    /// First sight of its lines: take the snapshot.\n    Snapshot(CodeSnapshot, Option<String>),\n    Placed(Option<String>),\n    Moved {\n        anchor: Anchor,\n        how: AnchorHow,\n        commit: Option<String>,\n        path: Option<String>,\n    },\n    Outdated,\n    Orphaned(OrphanReason),\n}"
    ],
    [
     "Lookup",
     737,
     "enum Lookup<'d> {\n    Found(&'d FileDiff),\n    Renamed(&'d FileDiff),\n    Missing,\n    Unsure,\n}"
    ],
    [
     "StaleCite",
     1183,
     "/// A brief cite that no longer points into the loaded diff.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct StaleCite {\n    /// The section (or tour step) the cite sits in.\n    pub section: String,\n    pub cite: Cite,\n    /// `file not in the diff` or `lines outside the diff`.\n    pub reason: &'static str,\n}"
    ],
    [
     "Owed",
     1477,
     "/// What a thread waits on the agent for.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum Owed {\n    /// A question nobody holds, or one whose answer failed or timed out.\n    Question,\n    /// The user had the last word.\n    Reply,\n    /// The attached agent claimed the question and has not replied.\n    Claimed,\n}"
    ]
   ],
   "store.rs": [
    [
     "SessionFile",
     101,
     "pub struct SessionFile;"
    ],
    [
     "Snapshot",
     214,
     "/// A session serialised under its lock, written without holding it.\n#[must_use = \"a snapshot saves nothing until written\"]\npub struct Snapshot {\n    path: PathBuf,\n    seq: u64,\n    bytes: Vec<u8>,\n}"
    ],
    [
     "WriteStep",
     265,
     "#[derive(Clone, Copy, PartialEq, Eq)]\nenum WriteStep {\n    Write,\n    Sync,\n    Rename,\n}"
    ],
    [
     "Msg",
     323,
     "enum Msg {\n    Wake,\n    Flush(Sender<io::Result<()>>),\n}"
    ],
    [
     "Autosave",
     329,
     "/// Background session saver. Dropping it flushes pending changes.\npub struct Autosave {\n    tx: Option<SyncSender<Msg>>,\n    due: Arc<Mutex<Due>>,\n    worker: Option<JoinHandle<()>>,\n    notice: Arc<Mutex<Option<String>>>,\n}"
    ],
    [
     "Due",
     339,
     "/// When the next save is due, from what is pending: `debounce` after the last touch, at most\n/// `debounce * 5` after the first; a change that can wait at most [`Autosave::LATER`] after it.\n#[derive(Default)]\nstruct Due {\n    dirty_since: Option<Instant>,\n    touched: Option<Instant>,\n    later: Option<Instant>,\n}"
    ]
   ],
   "ui.rs": [
    [
     "CardAction",
     18,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub enum CardAction {\n    Toggle,\n    OpenReply,\n    /// Reply with a question for the agent (`@claude`): Ask on the user's own thread.\n    AskReply,\n    CancelReply,\n    Reply(String),\n    /// Send pressed on an empty reply box.\n    EmptyReply,\n    /// Set this disposition, or clear it when the thread already has it.\n    Disposition(Disposition),\n    /// Show the dismiss reasons; [`CardAction::Dismiss`] picks one.\n    OpenDismiss,\n    Dismiss(DismissReason),\n    /// The user agrees the thread was addressed.\n    Confirm,\n    Reopen,\n    Resolve,\n    /// Ask again after a failed, timed-out or cancelled answer.\n    Retry,\n    CancelAnswer,\n    /// Re-anchor an orphan where the cursor is.\n    Attach,\n    /// Close an orphan; its snapshot stays.\n    CloseOrphan,\n    EditMessage(String),\n    /// Removes the user's own thread; agents' threads are resolved or dismissed instead.\n    Delete,\n    /// The pointer entered (`true`) or left the card.\n    Hover(bool),\n}"
    ],
    [
     "ComposerMode",
     171,
     "/// The composer's two modes: a review comment, or a question the agent answers right away.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub enum ComposerMode {\n    #[default]\n    Comment,\n    Question,\n}"
    ],
    [
     "CardLook",
     308,
     "/// The colours a card paints beyond the kit's: its fill and ring, the focus outline, the drop\n/// shadow, the hairline between replies, and the avatars' (fill, letter) for the agent and you.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct CardLook {\n    pub fill: Color,\n    pub border: Color,\n    pub focus: Color,\n    pub shadow: Color,\n    pub hairline: Color,\n    pub agent: (Color, Color),\n    pub you: (Color, Color),\n}"
    ],
    [
     "ThreadCard",
     342,
     "pub struct ThreadCard<'t, S> {\n    thread: &'t Thread,\n    collapsed: bool,\n    focused: bool,\n    hovered: bool,\n    dismissing: bool,\n    settled_dim: bool,\n    now: Option<String>,\n    location: Option<String>,\n    lines: Option<String>,\n    look: Option<CardLook>,\n    reply: Option<(TextEdit, EditAccess<S>)>,\n    on_action: Option<ActionFn<S>>,\n    avatars: Option<Pictures<'t>>,\n}"
    ],
    [
     "Composer",
     1205,
     "/// A comment box: the anchor it comments on, the selected text, and a growing text area.\n/// Enter adds a line, Ctrl+Enter submits the trimmed text (and clears the box), Esc cancels.\n/// Unfocused, it leaves every key to the window (`j`/`k` move the diff); focused, it keeps them.\n/// Given a [`ComposerMode`] it shows the Comment | Question tabs (Ctrl+1/2), the type picker and\n/// blocking toggle in Comment mode, `+ suggestion`, `⤢` and Send.\npub struct Composer<S> {\n    edit: TextEdit,\n    access: EditAccess<S>,\n    key: String,\n    anchor_label: Option<String>,\n    preview: Option<String>,\n    placeholder: Option<String>,\n    mode: Option<ComposerMode>,\n    kind: ThreadKind,\n    blocking: bool,\n    rows: (usize, usize),\n    on_submit: Option<SubmitFn<S>>,\n    on_cancel: Option<CancelFn<S>>,\n    on_empty: Option<CancelFn<S>>,\n    on_mode: Option<ModeFn<S>>,\n    on_kind: Option<KindFn<S>>,\n    on_blocking: Option<CancelFn<S>>,\n    on_suggest: Option<CancelFn<S>>,\n    expand: Option<(bool, CancelFn<S>)>,\n    markdown_preview: Option<El>,\n    kind_open: bool,\n    on_kind_menu: Option<CancelFn<S>>,\n    look: Option<CardLook>,\n}"
    ]
   ]
  }
 },
 "rain-tree": {
  "root": "crates/rain-tree",
  "deps": [
   "rain-core",
   "rune",
   "rune-kit"
  ],
  "modules": {
   "file_icons.rs": [
    [
     "FileIcons",
     51,
     "/// The icons as one window draws them: each SVG rasterized once per size, display scale and\n/// light or dark variant, off the UI thread; a pending one draws nothing until its pixels land.\n#[derive(Default)]\npub struct FileIcons {\n    cache: RefCell<Option<ImageCache>>,\n    scale: Cell<f32>,\n    light: Cell<bool>,\n    images: RefCell<HashMap<(u8, bool, u32), Image>>,\n}"
    ]
   ],
   "lib.rs": [],
   "material.rs": [
    [
     "Svg",
     5,
     "pub(crate) struct Svg {\n    pub name: &'static str,\n    pub dark: &'static [u8],\n    /// The variant the theme draws on a light background, where it has one.\n    pub light: Option<&'static [u8]>,\n}"
    ]
   ],
   "model.rs": [
    [
     "NodeKind",
     11,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum NodeKind {\n    /// A repository root, by its index in the diff's repos.\n    Repo(u16),\n    Dir,\n    /// A file, by its index in [`TreeState::files`].\n    File(u32),\n}"
    ],
    [
     "Node",
     20,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Node {\n    /// The row's name: a file name, a folder (`a/b` when compacted) or a repo id.\n    pub name: String,\n    pub kind: NodeKind,\n}"
    ],
    [
     "FileEntry",
     33,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct FileEntry {\n    /// `<repoId>/<path>`: the tree node id and the key every callback reports.\n    pub key: String,\n    pub repo: u16,\n    pub path: String,\n    pub old_path: Option<String>,\n    pub name: String,\n    pub status: FileStatus,\n    pub binary: bool,\n    pub generated: bool,\n    pub additions: u32,\n    pub deletions: u32,\n    pub comments: u32,\n    pub tag: FileTag,\n    pub viewed: bool,\n    /// The key, lowercased once for the text filter.\n    search: String,\n    /// Where the file name starts in `search`.\n    name_at: usize,\n}"
    ],
    [
     "TreeFilter",
     56,
     "/// What the tree shows. An empty `tags` set means every tag; an empty `repos` set every repo.\n#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct TreeFilter {\n    pub tags: BTreeSet<FileTag>,\n    /// Repo indexes, as in [`FileEntry::repo`].\n    pub repos: BTreeSet<u16>,\n    pub unviewed_only: bool,\n    pub commented_only: bool,\n    /// Whitespace-separated terms; each must match the path (see [`text_matches`]).\n    pub text: String,\n}"
    ],
    [
     "Progress",
     82,
     "/// Viewed counts for the header: overall and for must-review files, ignoring the filter.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct Progress {\n    pub viewed: u32,\n    pub total: u32,\n    pub must_viewed: u32,\n    pub must_total: u32,\n}"
    ],
    [
     "TreeState",
     91,
     "/// The file tree's data: the files, their tags, viewed marks and comment counts, the filter\n/// and the outline (a rune-kit [`TreeModel`]) the view draws.\npub struct TreeState {\n    pub files: Vec<FileEntry>,\n    pub model: TreeModel<Node>,\n    pub filter: TreeFilter,\n    /// The text box bound to `filter.text`.\n    pub filter_edit: TextEdit,\n    by_key: HashMap<String, u32>,\n    matches: Vec<bool>,\n    /// Per tag: files that pass every filter but the tag one (what the chip would show).\n    tag_counts: BTreeMap<FileTag, u32>,\n    /// Per repo index: files that pass every filter but the repo one.\n    repo_counts: BTreeMap<u16, u32>,\n    /// The repo roots in tree order: (repo index, shown name).\n    repos: Vec<(u16, String)>,\n    /// Per tag over all files: (viewed, total).\n    tag_progress: BTreeMap<FileTag, (u32, u32)>,\n    /// Per folder or repo node: (viewed, total) over the files the filter shows under it.\n    folder_counts: HashMap<String, (u32, u32)>,\n    progress: Progress,\n    /// Bumped each time the filter is applied, so a cache of what it shows can tell.\n    filtered: u64,\n    /// Points of the tree's viewport, for Page Up and Page Down.\n    pub(crate) viewport: f32,\n}"
    ]
   ],
   "sample.rs": [
    [
     "Sample",
     7,
     "pub struct Sample {\n    pub files: Vec<FileDiff>,\n    pub repos: Vec<RepoInfo>,\n    pub tags: BTreeMap<String, FileTag>,\n    pub viewed: BTreeSet<String>,\n    pub comments: BTreeMap<String, u32>,\n}"
    ]
   ],
   "view.rs": [
    [
     "TreeView",
     41,
     "/// The file tree panel over a [`TreeState`] in the app's state `S`: progress, a filter box,\n/// repo chips (with more than one repo), tag chips, a group bar when one tag is chosen, and the virtualised rows, each with a viewed\n/// checkbox first.\n///\n/// Callbacks run after the [`TreeState`] has changed: `on_viewed` once per file whose mark\n/// changed (also for folder and group marks), so the app persists from that one place.\npub struct TreeView<S> {\n    get: Get<S>,\n    get_mut: GetMut<S>,\n    on_open: Option<KeyFn<S>>,\n    on_select: Option<KeyFn<S>>,\n    on_viewed: Option<ViewedFn<S>>,\n    on_mark_group_viewed: Option<TagFn<S>>,\n    on_filter_change: Option<FilterFn<S>>,\n    icons: Option<GetIcons<S>>,\n    header: bool,\n    rows: bool,\n    progress: bool,\n    filter_box: bool,\n    chips: bool,\n}"
    ],
    [
     "Hooks",
     58,
     "/// The callbacks, shared by the header, the rows and the key handler.\nstruct Hooks<S> {\n    get: Get<S>,\n    get_mut: GetMut<S>,\n    on_open: Option<KeyFn<S>>,\n    on_select: Option<KeyFn<S>>,\n    on_viewed: Option<ViewedFn<S>>,\n    on_mark_group_viewed: Option<TagFn<S>>,\n    on_filter_change: Option<FilterFn<S>>,\n}"
    ]
   ]
  }
 },
 "rain-diagram": {
  "root": "crates/rain-diagram",
  "deps": [
   "rain-core",
   "rune",
   "rune-kit",
   "rune-mermaid"
  ],
  "modules": {
   "arch.rs": [
    [
     "SeatedRow",
     177,
     "struct SeatedRow<'g> {\n    grid: usize,\n    nodes: Vec<&'g GraphNode>,\n}"
    ],
    [
     "Keys",
     182,
     "struct Keys {\n    fall: HashMap<String, f32>,\n    side: HashMap<String, f32>,\n}"
    ],
    [
     "Seating",
     279,
     "struct Seating<'g> {\n    rows_by_lane: BTreeMap<usize, Vec<SeatedRow<'g>>>,\n    row_count: usize,\n}"
    ],
    [
     "Face",
     318,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]\nenum Face {\n    Left,\n    Right,\n    Top,\n    Bottom,\n}"
    ],
    [
     "X",
     326,
     "#[derive(Clone, Copy, Debug)]\nenum X {\n    At(f32),\n    Corridor(usize),\n}"
    ],
    [
     "Y",
     332,
     "#[derive(Clone, Copy, Debug)]\nenum Y {\n    At(f32),\n    Band(usize),\n}"
    ],
    [
     "Card",
     337,
     "struct Card {\n    rect: [f32; 4],\n    lane: usize,\n    row: usize,\n}"
    ],
    [
     "Plan",
     343,
     "struct Plan<'g> {\n    edge: &'g GraphEdge,\n    from: (usize, Face),\n    to: (usize, Face),\n    /// Interior corners between the two ports.\n    via: Vec<(X, Y)>,\n}"
    ]
   ],
   "design.rs": [
    [
     "DiagramStyle",
     111,
     "/// Every colour a diagram paints, per theme (PR Lens `Palette`).\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct DiagramStyle {\n    pub dark: bool,\n    pub background: Color,\n    pub dot: Color,\n    pub lane: Color,\n    pub card: Color,\n    pub card_border: Color,\n    pub foreground: Color,\n    pub muted: Color,\n    pub edge: Color,\n    pub chip: Color,\n    pub pill: Color,\n    pub pill_border: Color,\n    pub lifeline: Color,\n    pub added: Color,\n    pub added_text: Color,\n    pub added_fill: Color,\n    pub added_border: Color,\n    pub modified: Color,\n    pub modified_text: Color,\n    pub modified_fill: Color,\n    pub modified_border: Color,\n    pub removed: Color,\n    pub removed_text: Color,\n    pub removed_fill: Color,\n    pub removed_border: Color,\n    pub neutral_fill: Color,\n    pub shadow: Color,\n    /// The reviewed share of a node's files: its bar and the tint laid over a fully viewed card\n    /// (see-through, or it hides the card's text).\n    pub viewed: Color,\n    pub viewed_fill: Color,\n    /// A node's thread-count badge; the selection ring is `foreground`.\n    pub thread: Color,\n    pub thread_text: Color,\n    /// One hue per key family in the data-model lens; none of them is a delta tone.\n    pub keys: [Color; 5],\n    pub key_fills: [Color; 5],\n}"
    ]
   ],
   "draw.rs": [
    [
     "Zoom",
     18,
     "#[derive(Clone, Copy, Debug, PartialEq)]\npub enum Zoom {\n    /// Shrinks to fit the viewport's width (never past 100 %).\n    Fit,\n    P100,\n    P150,\n    Custom(f32),\n}"
    ],
    [
     "DiagramEvent",
     51,
     "/// What a press, hover or pinch on the diagram reports.\n#[derive(Clone, Debug, PartialEq)]\npub enum DiagramEvent {\n    Node(String),\n    Edge(String),\n    Table(String),\n    Column {\n        table: String,\n        column: String,\n    },\n    Index {\n        table: String,\n        name: String,\n    },\n    Message {\n        flow: String,\n        id: String,\n    },\n    Lane(String),\n    Relation(String),\n    /// The item under the pointer changed; `None` once it leaves every item.\n    Hover(Option<ItemId>),\n    /// Ctrl + wheel or a pinch asked for this scale.\n    Zoom(f32),\n}"
    ],
    [
     "NodeMark",
     106,
     "/// Review progress drawn on a node: the share of its files marked viewed and its open threads.\n#[derive(Clone, Copy, Debug, Default, PartialEq)]\npub struct NodeMark {\n    /// 0.0 ..= 1.0.\n    pub viewed: f32,\n    pub threads: usize,\n}"
    ],
    [
     "Diagram",
     121,
     "/// A laid-out lens as an element tree.\npub struct Diagram<'l, S> {\n    layout: &'l Layout,\n    style: DiagramStyle,\n    hover: Option<ItemId>,\n    zoom: Zoom,\n    viewport: (f32, f32),\n    fit_grow: f32,\n    fit_min: f32,\n    key: String,\n    on_event: Option<Handler<S>>,\n    marks: BTreeMap<String, NodeMark>,\n    selected: Option<String>,\n}"
    ],
    [
     "Paint",
     136,
     "/// One frame's paint settings: the scale and the veil.\nstruct Paint<'a> {\n    k: f32,\n    st: &'a DiagramStyle,\n    lit: Option<BTreeSet<ItemId>>,\n    hovered: Option<&'a ItemId>,\n}"
    ],
    [
     "Stroke",
     850,
     "struct Stroke {\n    color: Color,\n    width: f32,\n    dash: Option<(f32, f32)>,\n    glow: bool,\n    open_head: bool,\n}"
    ]
   ],
   "flow.rs": [
    [
     "Column",
     13,
     "struct Column<'g> {\n    node: &'g str,\n    label: String,\n    subtitle: Option<String>,\n    kind: String,\n    delta: GraphDelta,\n    badges: Vec<String>,\n}"
    ]
   ],
   "layout.rs": [
    [
     "ItemId",
     11,
     "/// What a placed box or route stands for. Ids are the document's own.\n#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum ItemId {\n    /// An architecture lane, or a data-model store (drawn as a lane).\n    Lane(String),\n    Node(String),\n    Edge(String),\n    Participant {\n        flow: String,\n        node: String,\n    },\n    Message {\n        flow: String,\n        id: String,\n    },\n    Table(String),\n    Column {\n        table: String,\n        column: String,\n    },\n    Index {\n        table: String,\n        name: String,\n    },\n    Relation(String),\n    /// The closing \"+ N more\" row of a folded table; `indexes` for the index section's.\n    Fold {\n        table: String,\n        indexes: bool,\n    },\n    /// A sync call's activation bar on a participant's lifeline.\n    Activation {\n        flow: String,\n        node: String,\n        at: usize,\n    },\n    /// A note beside a message, or the band around a repeated one.\n    Note {\n        flow: String,\n        id: String,\n    },\n    Repeat {\n        flow: String,\n        id: String,\n    },\n    Lifeline {\n        flow: String,\n        node: String,\n    },\n}"
    ],
    [
     "PlacedKind",
     94,
     "/// How a placed box is drawn.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum PlacedKind {\n    Lane,\n    Card,\n    Participant,\n    Table,\n    Column,\n    Index,\n    Fold,\n    Activation,\n    Note,\n    Repeat,\n}"
    ],
    [
     "Chip",
     109,
     "/// A key chip at the start of a table row.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Chip {\n    Primary,\n    Foreign,\n    Index,\n    UniqueIndex,\n    PlainIndex,\n}"
    ],
    [
     "Placed",
     130,
     "#[derive(Clone, Debug, PartialEq)]\npub struct Placed {\n    pub id: ItemId,\n    pub kind: PlacedKind,\n    /// `[x, y, width, height]` in diagram points.\n    pub rect: [f32; 4],\n    pub label: String,\n    pub subtitle: Option<String>,\n    pub delta: GraphDelta,\n    /// Badges as shown above a card, the delta badge last (already fitted to the card).\n    pub badges: Vec<String>,\n    pub emphasis: EdgeEmphasis,\n    /// The node kind for a card's glyph, or nothing.\n    pub glyph: Option<String>,\n    pub chip: Option<Chip>,\n    /// Hue index of a key chip (data model), when its column is a relation end.\n    pub family: Option<usize>,\n    /// Right-aligned secondary text: a column's type, an index's columns.\n    pub aside: Option<String>,\n    /// A changed column's old type, drawn struck before `aside`.\n    pub previous: Option<String>,\n    pub title_size: f32,\n    /// The box this one sits in (node → lane, column → table, ...).\n    pub parent: Option<ItemId>,\n}"
    ],
    [
     "RouteKind",
     187,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum RouteKind {\n    Edge,\n    Sync,\n    Async,\n    Return,\n    SelfCall,\n    Relation { enforced: bool },\n    Lifeline,\n}"
    ],
    [
     "Route",
     198,
     "#[derive(Clone, Debug, PartialEq)]\npub struct Route {\n    pub id: ItemId,\n    pub kind: RouteKind,\n    /// The corners the line turns at, start to end; the head (if any) points at the last.\n    pub points: Vec<[f32; 2]>,\n    /// Label text and its pill box.\n    pub label: Option<(String, [f32; 4])>,\n    pub delta: GraphDelta,\n    pub emphasis: EdgeEmphasis,\n    pub head: bool,\n    /// Key family hue (data model).\n    pub family: Option<usize>,\n    /// What the route joins, for the hover veil.\n    pub ends: Option<(ItemId, ItemId)>,\n}"
    ],
    [
     "Layout",
     244,
     "/// One lens laid out: the atlas plus everything the painter needs.\n#[derive(Clone, Debug, PartialEq)]\npub struct Layout {\n    pub lens: GraphLens,\n    pub title: String,\n    pub width: f32,\n    pub height: f32,\n    pub items: Vec<Placed>,\n    pub routes: Vec<Route>,\n}"
    ],
    [
     "Bounds",
     254,
     "#[derive(Clone, Copy, Debug)]\nstruct Bounds {\n    min: [f32; 2],\n    max: [f32; 2],\n}"
    ]
   ],
   "lib.rs": [],
   "mermaid.rs": [],
   "model.rs": [
    [
     "ColumnFold",
     17,
     "pub struct ColumnFold<'g> {\n    pub shown: Vec<&'g GraphTableColumn>,\n    pub hidden: usize,\n    pub unchanged_only: bool,\n}"
    ],
    [
     "Side",
     143,
     "#[derive(Clone, Copy, PartialEq, Eq, Debug)]\nenum Side {\n    Left,\n    Right,\n}"
    ],
    [
     "LanePlan",
     148,
     "struct LanePlan {\n    from_side: Side,\n    to_side: Side,\n    corridors: Vec<usize>,\n    over: bool,\n}"
    ],
    [
     "PlacedTable",
     201,
     "struct PlacedTable {\n    rect: [f32; 4],\n    rows: HashMap<String, f32>,\n}"
    ]
   ],
   "scope.rs": [
    [
     "Scoped",
     11,
     "/// The slice of a graph one picture draws.\n#[derive(Clone, Debug, Default, PartialEq)]\npub struct Scoped<'g> {\n    pub lanes: Vec<&'g GraphLane>,\n    pub nodes: Vec<&'g GraphNode>,\n    pub edges: Vec<&'g GraphEdge>,\n    pub flows: Vec<&'g GraphFlow>,\n    pub stores: Vec<&'g GraphStore>,\n    pub tables: Vec<&'g GraphTable>,\n    pub relations: Vec<&'g GraphRelation>,\n}"
    ]
   ]
  }
 },
 "rain-overview": {
  "root": "crates/rain-overview",
  "deps": [
   "globset",
   "rain-core",
   "serde",
   "serde_json",
   "serde_path_to_error"
  ],
  "modules": {
   "brief.rs": [
    [
     "OutsideCite",
     52,
     "/// A cite that points at lines no hunk of its file shows.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct OutsideCite {\n    pub section: String,\n    pub path: String,\n    pub lines: (u32, u32),\n}"
    ],
    [
     "StaleSha",
     61,
     "/// The Brief refers to a different revision of this repository.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct StaleSha {\n    pub repo: String,\n    pub written: String,\n    pub loaded: String,\n}"
    ],
    [
     "OpaqueLabel",
     69,
     "/// An opaque label in a section's prose. The section id is suitable for authoring feedback.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize)]\npub struct OpaqueLabel {\n    pub section: String,\n    pub label: String,\n}"
    ],
    [
     "ProseCheck",
     77,
     "/// Advisory feedback available even before the diff is loaded. Empty lists are omitted.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct ProseCheck {\n    #[serde(skip_serializing_if = \"Vec::is_empty\")]\n    pub opaque_labels: Vec<OpaqueLabel>,\n    #[serde(skip_serializing_if = \"Vec::is_empty\")]\n    pub prose_warnings: Vec<String>,\n}"
    ],
    [
     "BriefCheck",
     132,
     "/// What `GET /api/brief` reports as `check`.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct BriefCheck {\n    /// Cited paths that name no file of the diff.\n    pub phantom_paths: Vec<String>,\n    pub cites_outside_diff: Vec<OutsideCite>,\n    /// Real changes no cite names and `notCovered` does not exclude.\n    pub files_not_cited: Vec<String>,\n    pub stale: Vec<StaleSha>,\n    /// Advisory writing feedback.\n    #[serde(flatten)]\n    pub prose: ProseCheck,\n}"
    ],
    [
     "CheckInput",
     148,
     "/// What [`check`] reads from the session and the loaded diff.\npub struct CheckInput<'a> {\n    /// Every file key of the diff, in reading order.\n    pub keys: &'a [String],\n    /// Keys excluded from citation coverage, such as generated files and lockfiles.\n    pub noise: &'a BTreeSet<String>,\n    /// `(repo id, loaded target sha)` per repo.\n    pub targets: &'a [(String, String)],\n    /// `None` skips the line check.\n    pub shown: Option<ShownFn<'a>>,\n}"
    ],
    [
     "CodeRef",
     217,
     "/// A backticked span in prose that names a diff file, optionally with lines: `VoucherService.cs:27-31`.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct CodeRef {\n    /// Byte range of the span's text inside the prose, backticks excluded.\n    pub range: Range<usize>,\n    pub key: String,\n    pub lines: Option<(u32, u32)>,\n}"
    ],
    [
     "Step",
     303,
     "/// A tour step whose cite resolved against the diff.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Step {\n    pub step: TourStep,\n    /// `None` when the cite names no file of the diff.\n    pub key: Option<String>,\n}"
    ]
   ],
   "chapters.rs": [
    [
     "ChapterItem",
     19,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct ChapterItem {\n    pub repo_path: String,\n    /// 1-based inclusive line range on `revision`, when the overview names one.\n    pub lines: Option<(u32, u32)>,\n    pub revision: GraphRevision,\n}"
    ],
    [
     "Chapter",
     27,
     "#[derive(Clone, Debug, PartialEq)]\npub struct Chapter {\n    pub id: String,\n    pub title: String,\n    /// Markdown.\n    pub body: String,\n    pub items: Vec<ChapterItem>,\n    pub cites: Vec<CiteRef>,\n    /// The most important tag among its items.\n    pub tag: FileTag,\n}"
    ],
    [
     "Chapters",
     39,
     "#[derive(Clone, Debug, Default, PartialEq)]\npub struct Chapters {\n    pub chapters: Vec<Chapter>,\n    /// Diff files in no chapter, in `files` order: the \"Other changes\" chapter.\n    pub other: Vec<String>,\n    /// Files in `other` that still need reading (not formatting-only, generated or ignored).\n    pub uncovered_count: usize,\n}"
    ],
    [
     "Collector",
     66,
     "struct Collector<'a> {\n    in_diff: &'a BTreeSet<&'a str>,\n    items: Vec<ChapterItem>,\n}"
    ]
   ],
   "coverage.rs": [],
   "diagrams.rs": [],
   "lib.rs": [],
   "paths.rs": [
    [
     "CollectedFileRef",
     14,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct CollectedFileRef {\n    pub path: String,\n    /// Relative to the graph, e.g. `nodes[3].files[0].path`.\n    pub json_path: String,\n}"
    ]
   ],
   "queue.rs": [
    [
     "QueueKind",
     10,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub enum QueueKind {\n    File { repo_path: String, tag: FileTag },\n    Thread { id: String, repo_path: String },\n    Group { tag: FileTag, files: Vec<String> },\n}"
    ],
    [
     "QueueItem",
     17,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct QueueItem {\n    pub kind: QueueKind,\n    pub needs_you: bool,\n}"
    ],
    [
     "WaitingThread",
     24,
     "/// A thread whose last word is not the user's.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct WaitingThread {\n    pub id: String,\n    pub repo_path: String,\n}"
    ]
   ],
   "schema.rs": [
    [
     "DiagramSchema",
     12,
     "/// One of the four diagram schemas, by its letter in rain-lab.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum DiagramSchema {\n    A,\n    B,\n    C,\n    S,\n}"
    ]
   ],
   "tags.rs": [
    [
     "Rated",
     76,
     "/// What the reading order says about one file: its place in the narrative, risk and why.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Rated {\n    pub order: usize,\n    pub risk: Option<RiskLevel>,\n    pub why: String,\n}"
    ],
    [
     "Budget",
     139,
     "/// Changed lines per tier and the sessions they take at [`Budget::LINES_PER_SESSION`].\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct Budget {\n    pub must: u64,\n    pub review: u64,\n    pub uncovered: u64,\n    pub skim: u64,\n    pub grouped: u64,\n    pub sessions: u64,\n}"
    ]
   ],
   "targets.rs": [
    [
     "ScopedGraph",
     136,
     "/// The slice of a graph one picture draws.\n#[derive(Clone, Debug, Default)]\npub struct ScopedGraph<'a> {\n    pub lanes: Vec<&'a GraphLane>,\n    pub nodes: Vec<&'a GraphNode>,\n    pub edges: Vec<&'a GraphEdge>,\n    pub flows: Vec<&'a GraphFlow>,\n    pub stores: Vec<&'a GraphStore>,\n    pub tables: Vec<&'a GraphTable>,\n    pub relations: Vec<&'a GraphRelation>,\n}"
    ]
   ],
   "validate.rs": [
    [
     "Loaded",
     19,
     "/// A document that passed every check, with what the renderer can draw and non-fatal findings.\n#[derive(Clone, Debug)]\npub struct Loaded {\n    pub document: OverviewDocument,\n    pub targets: Vec<RenderTarget>,\n    pub warnings: Vec<String>,\n}"
    ],
    [
     "Shape",
     162,
     "/// Collects structural findings under one code (`INVALID_OVERVIEW` or `INVALID_DOCUMENT`).\nstruct Shape<'a> {\n    code: &'static str,\n    out: &'a mut Vec<Issue>,\n}"
    ],
    [
     "Wrapper",
     246,
     "#[derive(Deserialize, Serialize)]\n#[serde(rename_all = \"camelCase\")]\nstruct Wrapper {\n    format: String,\n    title: String,\n    repos: Vec<OverviewRepo>,\n    #[serde(default)]\n    reading_order: Vec<RepoReadingOrder>,\n    #[serde(default)]\n    phases: Vec<OverviewPhase>,\n    #[serde(default)]\n    notes: Vec<OverviewNote>,\n}"
    ]
   ]
  }
 },
 "rain-lab": {
  "root": "crates/rain-lab",
  "deps": [
   "rain-core",
   "rain-diagram",
   "rune",
   "rune-kit",
   "serde",
   "serde_json"
  ],
  "modules": {
   "lab.rs": [
    [
     "Scrub",
     22,
     "/// The scrubber's values, moved with the timeline without a rebuild.\n#[derive(Clone)]\npub struct Scrub {\n    /// The filled part of the track.\n    pub fill: Live<[f32; 4]>,\n    /// The thumb's offset along the track.\n    pub thumb: Live<[f32; 2]>,\n    /// `1.2 s / 4.0 s`.\n    pub time: LiveText,\n    /// `Step 2 of 5 · Checked, then stored`.\n    pub step: LiveText,\n}"
    ],
    [
     "Key",
     45,
     "#[derive(Clone, PartialEq)]\nstruct Key {\n    style: usize,\n    schema: SchemaId,\n    pick: Option<String>,\n    size: [i32; 2],\n    ink: DiagramStyle,\n}"
    ],
    [
     "Lab",
     53,
     "pub struct Lab {\n    /// The documents drawn; `None` is the built-in samples.\n    data: Option<Rc<Samples>>,\n    style: usize,\n    schema: SchemaId,\n    pub clock: Clock,\n    /// The sample's raw JSON is shown.\n    pub raw: bool,\n    pick: Option<String>,\n    /// The OS asks for reduced motion, as the last view saw it.\n    pub reduced: Cell<bool>,\n    pub scrub: Scrub,\n    rig: RefCell<Option<(Key, Rc<Rig>)>>,\n    /// The step the timeline was last in.\n    step_seen: Cell<Option<usize>>,\n    /// What the scrubber's texts last said, in tenths of a second and a step, so a frame that\n    /// changes neither formats nothing.\n    shown: Cell<Option<(i32, Option<usize>)>>,\n}"
    ]
   ],
   "lib.rs": [],
   "motion.rs": [
    [
     "Run",
     29,
     "#[derive(Clone, Copy, Debug, PartialEq)]\nenum Run {\n    Paused,\n    /// Play was pressed; the next tick anchors the timeline to the host clock it sees, so an\n    /// old host time (a poll long ago) is never counted as played.\n    Starting,\n    Playing {\n        host: f32,\n        from: f32,\n    },\n}"
    ],
    [
     "Tick",
     42,
     "/// What a tick did.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Tick {\n    /// Paused: nothing moved and nothing was published.\n    Idle,\n    /// The timeline moved within its step.\n    Moved,\n    /// The timeline moved into another step.\n    Stepped,\n    /// The timeline reached its end or the stop it was playing to, and paused.\n    Ended,\n}"
    ],
    [
     "Clock",
     56,
     "/// A play, pause and scrub clock over a timeline `duration` seconds long, driven by the host's\n/// frame clock (seconds) only while it plays.\n#[derive(Clone, Debug, PartialEq)]\npub struct Clock {\n    t: f32,\n    duration: f32,\n    speed: f32,\n    run: Run,\n    /// Where a step forward stops.\n    stop: Option<f32>,\n}"
    ],
    [
     "Track",
     256,
     "/// A value with keys on the timeline, eased between them and held before the first and after\n/// the last.\n#[derive(Clone)]\npub struct Track<T: LiveValue + Lerp> {\n    pub live: Live<T>,\n    keys: Arc<Vec<(f32, T)>>,\n}"
    ],
    [
     "Change",
     297,
     "/// What happens to one keyed mark between the two states.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Change {\n    /// Only in the after state: it grows and fades in.\n    Enter,\n    /// In both, somewhere else: it glides.\n    Move,\n    /// Only in the before state: it shrinks and fades out.\n    Leave,\n    /// In both, in the same place.\n    Stay,\n}"
    ],
    [
     "Keyed",
     328,
     "/// One mark's rect and opacity through a before → after change in the window\n/// `[start, start + dur]`.\n#[derive(Clone)]\npub struct Keyed {\n    pub rect: Live<[f32; 4]>,\n    pub alpha: Live<f32>,\n    pub change: Change,\n    from: ([f32; 4], f32),\n    to: ([f32; 4], f32),\n    start: f32,\n    dur: f32,\n}"
    ],
    [
     "WriteOn",
     391,
     "/// A canvas's strokes drawing on (or off) in the window `[start, start + dur]`, through\n/// `Shape::trimmed` and `El::live_trim`: no shape is rebuilt.\n#[derive(Clone)]\npub struct WriteOn {\n    pub trim: Live<[f32; 2]>,\n    start: f32,\n    dur: f32,\n    undraw: bool,\n}"
    ],
    [
     "Pulse",
     471,
     "/// A dot running along a polyline by arc length: from `start`, one run each `period` seconds,\n/// once or on repeat, fading in and out at the ends.\n#[derive(Clone)]\npub struct Pulse {\n    /// The dot's top-left, for `El::live_offset`.\n    pub pos: Live<[f32; 2]>,\n    pub alpha: Live<f32>,\n    points: Arc<Vec<[f32; 2]>>,\n    cum: Arc<Vec<f32>>,\n    start: f32,\n    period: f32,\n    repeat: bool,\n    size: f32,\n}"
    ],
    [
     "Camera",
     540,
     "/// A pan and zoom over a world element `view` points big: bind [`Camera::bind`] on the element\n/// holding the whole picture. Scale is about the element's centre, as `El::live_scale` scales.\n#[derive(Clone)]\npub struct Camera {\n    pub offset: Live<[f32; 2]>,\n    pub scale: Live<f32>,\n    view: [f32; 2],\n    /// `(t, centre, zoom)` keys, when the timeline moves the camera.\n    keys: Arc<Vec<(f32, [f32; 2], f32)>>,\n}"
    ],
    [
     "Marks",
     615,
     "#[derive(Default)]\nstruct Marks {\n    lit: BTreeSet<String>,\n    /// Per id: its opacity (dimmed when something else is lit) and its lit weight (1 when lit).\n    marks: HashMap<String, (Live<f32>, Live<f32>)>,\n}"
    ],
    [
     "Highlight",
     632,
     "/// One channel of lit ids (what hover points at, or what a step focuses) and, per id, the\n/// values bound to its marks. Setting it moves only those values: no view is rebuilt.\n#[derive(Clone, Default)]\npub struct Highlight(Arc<Mutex<Marks>>);"
    ],
    [
     "FocusTrack",
     716,
     "/// A highlight channel driven by the timeline: from each key's `t`, its ids are lit.\n#[derive(Clone)]\npub struct FocusTrack {\n    pub channel: Highlight,\n    keys: Arc<Vec<(f32, Vec<String>)>>,\n}"
    ],
    [
     "Step",
     750,
     "/// A named point on the timeline: Step back and forward move between them.\n#[derive(Clone, Debug, PartialEq)]\npub struct Step {\n    pub at: f32,\n    pub label: String,\n}"
    ],
    [
     "Rig",
     757,
     "/// Everything one style animates, built once per style, schema and canvas size: its laid-out\n/// data, the timeline's length and steps, and the values the timeline moves.\npub struct Rig {\n    pub duration: f32,\n    pub steps: Vec<Step>,\n    /// What hover lights.\n    pub highlight: Highlight,\n    /// What the timeline focuses.\n    pub focus: Highlight,\n    pub camera: Camera,\n    tracks: Vec<Box<dyn Animate>>,\n    data: Box<dyn Any>,\n    published: Cell<u64>,\n}"
    ]
   ],
   "schema/calls.rs": [
    [
     "CallTrees",
     12,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct CallTrees {\n    pub title: String,\n    /// The call tree under the entry points, with each frame's own work before and after.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub calls: Option<CallFrame>,\n    /// More call trees to compare before and after, such as one query's under a given load.\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub profiles: Vec<Profile>,\n}"
    ],
    [
     "Profile",
     24,
     "/// A named call tree: what was measured, and under what conditions.\n#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct Profile {\n    pub title: String,\n    pub calls: CallFrame,\n}"
    ],
    [
     "CallFrame",
     32,
     "/// One frame of a call tree: its own work (self time, in milliseconds per request) before and\n/// after the change; 0 before is a new call, 0 after a call that is gone.\n#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct CallFrame {\n    pub id: String,\n    pub name: String,\n    #[serde(default)]\n    pub before: f32,\n    #[serde(default)]\n    pub after: f32,\n    #[serde(default)]\n    pub children: Vec<CallFrame>,\n}"
    ]
   ],
   "schema/check.rs": [],
   "schema/mod.rs": [
    [
     "SchemaId",
     26,
     "/// One of the four schemas.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub enum SchemaId {\n    /// Trace, paths and tour.\n    A,\n    /// Fields before and after.\n    B,\n    /// Call trees before and after.\n    C,\n    /// A hand-written scene script.\n    S,\n}"
    ],
    [
     "Samples",
     72,
     "/// One document per schema: the samples, or a review's diagrams.\n#[derive(Clone, Debug)]\npub struct Samples {\n    pub a: Trace,\n    pub b: States,\n    pub c: CallTrees,\n    pub s: Scene,\n}"
    ],
    [
     "Status",
     138,
     "/// What a change did to one thing, worked out from its before and after.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum Status {\n    Added,\n    Changed,\n    Removed,\n    Same,\n}"
    ]
   ],
   "schema/scene.rs": [
    [
     "Scene",
     12,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct Scene {\n    pub title: String,\n    /// The scene's own width and height, in points.\n    pub size: [f32; 2],\n    pub shapes: Vec<SceneShape>,\n    pub beats: Vec<Beat>,\n    #[serde(default)]\n    pub camera: Vec<SceneCamera>,\n}"
    ],
    [
     "ShapeKind",
     24,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum ShapeKind {\n    Box,\n    Text,\n    Path,\n    Dot,\n    Arrow,\n}"
    ],
    [
     "SceneShape",
     33,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct SceneShape {\n    pub id: String,\n    pub kind: ShapeKind,\n    /// Top-left for boxes and text, the start for paths, the centre for dots.\n    pub at: [f32; 2],\n    #[serde(default)]\n    pub props: Props,\n}"
    ],
    [
     "Props",
     44,
     "#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n#[serde(default)]\npub struct Props {\n    pub w: Option<f32>,\n    pub h: Option<f32>,\n    pub r: Option<f32>,\n    pub text: Option<String>,\n    /// For paths and arrows, in scene points.\n    pub points: Vec<[f32; 2]>,\n    /// What the change did to it; picks the colour. Absent is the same as `same`.\n    pub tone: Option<Status>,\n}"
    ],
    [
     "Verb",
     57,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum Verb {\n    /// Grows in.\n    Create,\n    /// Strokes draw on; text types on.\n    Write,\n    /// Changes size or shape.\n    Transform,\n    /// Travels to `to`.\n    Move,\n    /// Opacity from `to[0]` to `to[1]`.\n    Fade,\n    /// The camera frames it and the rest dims; an empty target ends focus.\n    Focus,\n    /// A dot runs along it.\n    Pulse,\n    /// Its label becomes `into`.\n    Morph,\n}"
    ],
    [
     "Beat",
     77,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct Beat {\n    /// Seconds from the start.\n    pub t: f32,\n    pub actions: Vec<Action>,\n    /// What the beat shows, in a sentence; `[[id]]` names a shape.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub say: Option<String>,\n}"
    ],
    [
     "Action",
     87,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct Action {\n    #[serde(rename = \"do\")]\n    pub verb: Verb,\n    pub target: String,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub to: Option<[f32; 2]>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub into: Option<String>,\n    #[serde(default = \"half\")]\n    pub dur: f32,\n}"
    ],
    [
     "SceneCamera",
     104,
     "#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]\npub struct SceneCamera {\n    pub t: f32,\n    /// In scene points.\n    pub center: [f32; 2],\n    pub zoom: f32,\n}"
    ]
   ],
   "schema/state.rs": [
    [
     "States",
     13,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct States {\n    pub title: String,\n    #[serde(default)]\n    pub fields: Vec<Field>,\n    #[serde(default)]\n    pub lineage: Vec<Lineage>,\n    /// Why a table, entity, DTO or screen holds the fields it does; for a new one, what it adds.\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub notes: Vec<Note>,\n}"
    ],
    [
     "Note",
     26,
     "/// A note on one card of fields: `card` reads `stage:Owner` (`db:Vouchers`), as field ids do.\n#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct Note {\n    pub card: String,\n    pub why: String,\n}"
    ],
    [
     "Field",
     35,
     "/// A data field at one stage of its trip: a column, an entity property, a DTO field, a UI\n/// control. Ids read `stage:Owner.name`; the owner names its card.\n#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Field {\n    pub id: String,\n    pub stage: Stage,\n    pub before: Option<FieldState>,\n    pub after: Option<FieldState>,\n    /// It is its owner's primary key.\n    #[serde(default, skip_serializing_if = \"std::ops::Not::not\")]\n    pub primary_key: bool,\n    /// The key a foreign key points at (another field's id).\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub references: Option<String>,\n    /// What the field is for; for a new or changed one, why the change made it so.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub why: Option<String>,\n}"
    ],
    [
     "Stage",
     53,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum Stage {\n    Db,\n    Entity,\n    Dto,\n    Ui,\n}"
    ],
    [
     "FieldState",
     65,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct FieldState {\n    pub name: String,\n    #[serde(rename = \"type\")]\n    pub ty: String,\n    #[serde(default)]\n    pub nullable: bool,\n}"
    ],
    [
     "Lineage",
     75,
     "/// One value's way from a source field to where it ends, through the fields between.\n#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct Lineage {\n    pub from: String,\n    pub to: String,\n    #[serde(default)]\n    pub via: Vec<String>,\n}"
    ]
   ],
   "schema/trace.rs": [
    [
     "Trace",
     12,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct Trace {\n    pub title: String,\n    pub entities: Vec<Entity>,\n    pub paths: Vec<TracePath>,\n    #[serde(default)]\n    pub tour: Vec<TourStep>,\n}"
    ],
    [
     "Entity",
     21,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct Entity {\n    pub id: String,\n    pub label: String,\n    /// `web` or `ui`, `api` or `domain`, `data` or `db`: its tier on the map.\n    pub layer: String,\n    /// The entity it sits inside: a component's page.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub parent: Option<String>,\n    /// A data object's fields worth naming when it travels.\n    #[serde(default, skip_serializing_if = \"Vec::is_empty\")]\n    pub fields: Vec<String>,\n}"
    ],
    [
     "TracePath",
     35,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct TracePath {\n    pub id: String,\n    pub name: String,\n    pub steps: Vec<TraceStep>,\n}"
    ],
    [
     "TraceStep",
     42,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct TraceStep {\n    pub from: String,\n    pub to: String,\n    /// What the call says: `RecordVoucher(id, amount)`.\n    pub call: String,\n    /// The data objects travelling with it.\n    #[serde(default)]\n    pub carries: Vec<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub fragment: Option<Fragment>,\n    pub status: Status,\n}"
    ],
    [
     "Fragment",
     57,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum Fragment {\n    Alt,\n    Loop,\n    Opt,\n}"
    ],
    [
     "TourStep",
     64,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\npub struct TourStep {\n    pub title: String,\n    /// `[[id]]` names an entity or a path.\n    pub text: String,\n    #[serde(default)]\n    pub focus: Vec<String>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub camera: Option<CameraKey>,\n}"
    ],
    [
     "CameraKey",
     76,
     "/// Limits on the camera while a step plays.\n#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]\npub struct CameraKey {\n    /// The most it zooms in while framing the step's focus.\n    pub zoom: f32,\n}"
    ],
    [
     "Span",
     83,
     "/// A piece of tour text: plain, or a `[[id]]` link.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Span<'a> {\n    Text(&'a str),\n    Link(&'a str),\n}"
    ]
   ],
   "style.rs": [
    [
     "Act",
     12,
     "/// What a style's press asks of the playground (see [`Cx::act`]).\n#[derive(Clone, Debug, PartialEq)]\npub enum Act {\n    /// The style's own selection (a frame to zoom into, a node to open); the rig is rebuilt\n    /// for it.\n    Pick(Option<String>),\n    /// Jump the timeline to these seconds.\n    Seek(f32),\n    /// Step back (-1) or forward (+1).\n    Step(i32),\n}"
    ],
    [
     "Cx",
     23,
     "/// What a style builds with.\npub struct Cx<'a> {\n    /// The documents drawn: the built-in samples, or a review's diagrams.\n    pub samples: &'a Samples,\n    /// The schema picked for this style (one of its [`Style::schemas`]).\n    pub schema: SchemaId,\n    /// Rain's component kit for the scheme on screen: text colours, surfaces, states.\n    pub kit: &'a rune_kit::Kit,\n    /// Rain's diagram colours for the scheme on screen: cards, edges, added, modified, removed.\n    pub ink: &'a DiagramStyle,\n    /// The canvas, in points.\n    pub size: [f32; 2],\n    /// The OS asks for reduced motion: draw end states, no springs.\n    pub reduced: bool,\n    /// The style's own selection ([`Act::Pick`]).\n    pub pick: Option<&'a str>,\n    /// Makes `e` send `act` to the playground when pressed.\n    pub act: &'a dyn Fn(El, Act) -> El,\n}"
    ]
   ],
   "styles/beats.rs": [
    [
     "Caption",
     11,
     "/// One beat's caption: a title, a sentence, and its opacity on the timeline.\npub(crate) struct Caption {\n    pub title: String,\n    pub text: String,\n    pub alpha: Track<f32>,\n}"
    ],
    [
     "Tracks",
     108,
     "/// Animations collected before the rig exists, added to it in one go.\n#[derive(Default)]\npub(crate) struct Tracks(Vec<Box<dyn Animate>>);"
    ],
    [
     "Boxed",
     122,
     "struct Boxed(Box<dyn Animate>);"
    ]
   ],
   "styles/bend.rs": [
    [
     "Span",
     13,
     "/// A cubic from one point to another: the rect it spans and its start, controls and end as\n/// fractions of that rect.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub(crate) struct Span {\n    pub rect: [f32; 4],\n    pub unit: [[f32; 2]; 4],\n}"
    ]
   ],
   "styles/flowchart.rs": [
    [
     "Flowchart",
     22,
     "pub struct Flowchart;"
    ],
    [
     "Placed",
     50,
     "/// One scene shape in scene points, with the values its beats move.\npub(crate) struct Placed {\n    pub id: String,\n    pub kind: ShapeKind,\n    /// Box, text: top-left and size; dot: centre box; path, arrow: their bounds.\n    pub rect: [f32; 4],\n    pub points: Vec<[f32; 2]>,\n    pub text: Option<String>,\n    pub morph: Option<String>,\n    pub tone: Status,\n    /// A box's status tag, in the box's own points: its word and rect.\n    pub tag: Option<(&'static str, [f32; 4])>,\n    /// Where a path's label sits, clear of boxes, lines, tags and other labels.\n    pub label_at: Option<[f32; 2]>,\n    pub alpha: Track<f32>,\n    pub scale: Track<f32>,\n    pub offset: Track<[f32; 2]>,\n    /// Every offset its moves take it to.\n    pub travel: Vec<[f32; 2]>,\n    pub reveal: Option<Track<[f32; 4]>>,\n    pub draw: Option<WriteOn>,\n    pub label_alpha: Track<f32>,\n    /// The old label fading out and the new one in.\n    pub swap: Option<(Track<f32>, Track<f32>)>,\n    pub pulses: Vec<Pulse>,\n}"
    ],
    [
     "Played",
     77,
     "/// A scene ready to play: its shapes in scene points, and the region of them the figure frames.\npub(crate) struct Played {\n    pub shapes: Vec<Placed>,\n    pub region: [f32; 4],\n}"
    ],
    [
     "Frame",
     83,
     "/// Where the takeaway, the figure, the legend and each beat's card sit.\npub(crate) struct Frame {\n    pub says: [f32; 4],\n    pub figure: [f32; 4],\n    pub legend_y: f32,\n    pub cards: Vec<[f32; 4]>,\n}"
    ],
    [
     "Chart",
     90,
     "pub(crate) struct Chart {\n    pub frame: Frame,\n    pub paras: Vec<Para>,\n    pub scene: Played,\n    pub says: String,\n    /// The statuses the scene shows, for the legend.\n    pub tones: Vec<Status>,\n}"
    ]
   ],
   "styles/icicle.rs": [
    [
     "Icicle",
     21,
     "pub struct Icicle;"
    ],
    [
     "Frame",
     53,
     "/// One frame placed for a zoom.\npub(crate) struct Frame {\n    pub id: String,\n    pub name: String,\n    pub parent: Option<usize>,\n    pub depth: usize,\n    /// Its rect before and after, on screen under the zoom.\n    pub before: [f32; 4],\n    pub after: [f32; 4],\n    /// Its work and its callees', before and after.\n    pub total: (f32, f32),\n    pub status: Status,\n    /// -1 (all of its work gone) to 1 (all of it new).\n    pub heat: f32,\n    pub rect: FrameRect,\n    pub fill: Track<Color>,\n}"
    ],
    [
     "FrameRect",
     72,
     "/// A frame's rect morphing from before to after in the morph window.\n#[derive(Clone)]\npub(crate) struct FrameRect {\n    pub live: Live<[f32; 4]>,\n    before: [f32; 4],\n    after: [f32; 4],\n}"
    ],
    [
     "Tick",
     90,
     "pub(crate) struct Tick {\n    pub ms: f32,\n    pub x: f32,\n}"
    ],
    [
     "Layout",
     96,
     "/// The icicle laid out for one canvas size and zoom.\npub(crate) struct Layout {\n    pub frames: Vec<Frame>,\n    pub focus: usize,\n    pub row: f32,\n    pub ticks: Vec<Tick>,\n    /// The after labels' opacity (the deltas, the before mark).\n    pub reveal: Track<f32>,\n    /// Where the time went, worked out from the call tree.\n    pub says: String,\n    /// The call trees to switch between: a label and the pick that shows each.\n    pub tabs: Vec<(String, Option<String>)>,\n    pub tab: usize,\n}"
    ],
    [
     "Boxed",
     464,
     "/// Puts a boxed track on the timeline.\nstruct Boxed(Box<dyn Animate>);"
    ]
   ],
   "styles/lineage.rs": [
    [
     "Lineage",
     23,
     "pub struct Lineage;"
    ],
    [
     "Card",
     52,
     "pub(crate) struct Card {\n    pub key: String,\n    pub title: String,\n    /// Why it is there, wrapped under the title.\n    pub note: Option<String>,\n    pub status: Status,\n    pub rest: [f32; 4],\n    pub rect: Track<[f32; 4]>,\n    pub alpha: Track<f32>,\n    pub head: Track<[f32; 2]>,\n}"
    ],
    [
     "Row",
     64,
     "pub(crate) struct Row {\n    pub id: String,\n    pub name: String,\n    pub why: Option<String>,\n    pub status: Status,\n    pub was_type: Option<String>,\n    pub now_type: Option<String>,\n    pub rest: [f32; 4],\n    pub offset: Track<[f32; 2]>,\n    pub alpha: Track<f32>,\n    pub tint: Track<f32>,\n    /// A retyped field's old and new types' opacity.\n    pub retype: Option<(Track<f32>, Track<f32>)>,\n    /// It reached the API before the change but never the UI.\n    pub dead_end: bool,\n    pub key: Option<KeyMark>,\n}"
    ],
    [
     "KeyMark",
     84,
     "/// A key field's tag: its owner's primary key, or a foreign key naming the field it points at.\n#[derive(Clone, Debug, PartialEq)]\npub(crate) enum KeyMark {\n    Primary,\n    /// The referenced field's id and its `Owner.name`.\n    Foreign(String, String),\n}"
    ],
    [
     "Hop",
     90,
     "pub(crate) struct Hop {\n    pub key: String,\n    pub from: String,\n    pub to: String,\n    pub status: Status,\n    pub unit: [[f32; 2]; 4],\n    pub rest: [f32; 4],\n    pub rect: Track<[f32; 4]>,\n    pub tint: Track<f32>,\n    pub trim: Option<WriteOn>,\n}"
    ],
    [
     "Key",
     104,
     "/// A foreign key between two rows of one column: a bow down the column's left side, its head\n/// at the key it points to.\npub(crate) struct Key {\n    pub from: String,\n    pub to: String,\n    pub status: Status,\n    pub span: Span,\n    pub trim: WriteOn,\n    /// The head lands as the bow finishes drawing.\n    pub head: Track<f32>,\n}"
    ],
    [
     "Flow",
     114,
     "pub(crate) struct Flow {\n    pub columns: Vec<(String, f32, f32)>,\n    pub cards: Vec<Card>,\n    pub rows: Vec<Row>,\n    pub hops: Vec<Hop>,\n    pub keys: Vec<Key>,\n    /// Ids of the fields on each lineage, and whether it reaches the UI after the change.\n    pub strands: Vec<(Vec<String>, bool)>,\n    pub pulses: Vec<(Pulse, Pulse)>,\n    pub captions: Vec<Caption>,\n    /// What the change does to the data, worked out from the sample.\n    pub says: String,\n    /// When the model changes, glides, the strands draw, the trips run, and after.\n    pub beats: [f32; 5],\n    pub duration: f32,\n}"
    ]
   ],
   "styles/mod.rs": [],
   "styles/paint.rs": [
    [
     "Tone",
     19,
     "/// The colours a mark takes for its change status.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Tone {\n    pub fill: Color,\n    pub border: Color,\n    pub text: Color,\n    /// Lines and arrows.\n    pub stroke: Color,\n}"
    ]
   ],
   "styles/tour.rs": [
    [
     "Tour",
     17,
     "pub struct Tour;"
    ],
    [
     "Frame",
     48,
     "/// Where the parts sit: the title, the figure across the top, a card per step under it (two to a\n/// row, four on a wide canvas), and the summary under the cards.\npub(crate) struct Frame {\n    pub head: [f32; 4],\n    pub figure: [f32; 4],\n    pub cards: Vec<[f32; 4]>,\n    pub upshot: [f32; 4],\n}"
    ],
    [
     "Para",
     129,
     "/// One tour step: the time it starts and how bright it is.\npub(crate) struct Para {\n    pub t: f32,\n    pub title: String,\n    pub alpha: Track<f32>,\n}"
    ],
    [
     "Chip",
     136,
     "/// A link in the prose: what it says, its colour and what hovering it lights.\npub(crate) struct Chip {\n    pub label: String,\n    pub colour: Color,\n    pub lights: Vec<String>,\n}"
    ],
    [
     "Data",
     142,
     "pub(crate) struct Data {\n    pub frame: Frame,\n    pub paras: Vec<Para>,\n    pub map: Map,\n    pub anim: Anim,\n    /// The summary, one sentence per path.\n    pub said: Vec<(usize, String)>,\n}"
    ]
   ],
   "styles/tour_map.rs": [
    [
     "Line",
     33,
     "pub(crate) struct Line {\n    pub id: String,\n    pub name: String,\n    pub colour: Color,\n}"
    ],
    [
     "Mark",
     41,
     "/// How a station is drawn.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub(crate) enum Mark {\n    /// A dot with its name beside it.\n    Dot,\n    /// A component inside a page box, its rect; the station sits on its exit side.\n    Chip([f32; 4]),\n    /// A page box's own station, on the box's exit side.\n    Port,\n}"
    ],
    [
     "Station",
     50,
     "pub(crate) struct Station {\n    pub id: String,\n    pub label: String,\n    pub at: [f32; 2],\n    /// Indexes into [`Map::lines`].\n    pub lines: Vec<usize>,\n    /// Every step through it is new.\n    pub new: bool,\n    pub label_at: [f32; 2],\n    /// What hovering it lights: itself, its lines and their stations.\n    pub lights: Vec<String>,\n    pub mark: Mark,\n}"
    ],
    [
     "District",
     79,
     "/// A layer's band behind its stations.\npub(crate) struct District {\n    pub label: String,\n    pub rect: [f32; 4],\n    /// Where its name goes: top left, or top right when the bands are stacked.\n    pub label_at: [f32; 2],\n}"
    ],
    [
     "PageBox",
     87,
     "/// A page drawn as a window holding its components.\npub(crate) struct PageBox {\n    pub id: String,\n    pub label: String,\n    pub rect: [f32; 4],\n    pub new: bool,\n}"
    ],
    [
     "Seg",
     95,
     "/// One step of one path: the stretch of line between two stations.\npub(crate) struct Seg {\n    pub line: usize,\n    pub from: String,\n    pub to: String,\n    pub call: String,\n    pub status: Status,\n    pub fragment: Option<Fragment>,\n    pub points: Vec<[f32; 2]>,\n    /// What the call carries, as a packet's label.\n    pub packet: Option<String>,\n}"
    ],
    [
     "Map",
     114,
     "/// The map laid out in a box `size` big.\npub(crate) struct Map {\n    pub size: [f32; 2],\n    pub lines: Vec<Line>,\n    pub stations: Vec<Station>,\n    pub segs: Vec<Seg>,\n    pub districts: Vec<District>,\n    pub boxes: Vec<PageBox>,\n    pub font: TextStyle,\n}"
    ],
    [
     "Packet",
     746,
     "/// A dot running one stretch, and a label saying what the call carries, held still beside the\n/// stretch while the dot runs so it can be read.\n#[derive(Clone)]\npub(crate) struct Packet {\n    pub line: usize,\n    pub pulse: Pulse,\n    pub label: Option<String>,\n    /// The label's top-left on the map: beside the stretch's middle, clear of names, stations\n    /// and components.\n    pub label_at: [f32; 2],\n    pub label_alpha: Option<Track<f32>>,\n}"
    ],
    [
     "Anim",
     858,
     "/// How the map moves: per stretch and station, `None` where it stays as drawn.\n#[derive(Clone, Default)]\npub(crate) struct Anim {\n    /// New stretches drawing on.\n    pub trim: Vec<Option<WriteOn>>,\n    /// A new stretch's fragment tag, landing with it.\n    pub tag: Vec<Option<Track<f32>>>,\n    /// The solid line of a removed stretch.\n    pub solid: Vec<Option<Track<f32>>>,\n    /// The dashed ghost a removed stretch leaves.\n    pub ghost: Vec<Option<Track<f32>>>,\n    /// The halo of a changed stretch.\n    pub halo: Vec<Option<Track<f32>>>,\n    /// New stations popping in, scale and opacity.\n    pub pop: Vec<Option<Track<f32>>>,\n    /// Interchange rings.\n    pub ring: Vec<Option<Track<f32>>>,\n    pub packets: Vec<Packet>,\n}"
    ]
   ]
  }
 },
 "rain-triage": {
  "root": "crates/rain-triage",
  "deps": [
   "rain-core",
   "rain-git",
   "rain-overview",
   "serde"
  ],
  "modules": {
   "lib.rs": [
    [
     "Group",
     26,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum Group {\n    Must,\n    Review,\n    Skim,\n    Tests,\n    Moves,\n    FormattingOnly,\n    Generated,\n    Lockfile,\n    Huge,\n    Binary,\n    Ignored,\n}"
    ],
    [
     "Reason",
     102,
     "/// Why a file is in its group. `trusted` reasons are facts about the diff (path rules, `-w`,\n/// renames); the rest are heuristics or the agent's word.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Reason {\n    pub group: Group,\n    pub trusted: bool,\n    pub text: String,\n}"
    ],
    [
     "Item",
     110,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Item {\n    /// `<repoId>/<path>`.\n    pub key: String,\n    pub group: Group,\n    pub reason: Reason,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub risk: Option<RiskLevel>,\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub why: Option<String>,\n    /// The one real line of an otherwise whitespace-only change.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub real_line: Option<u32>,\n    /// A test's subject, or a subject's test, by key.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub pair: Option<String>,\n    /// The old key of a renamed file and its changed line count.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub moved_from: Option<(String, u32)>,\n}"
    ],
    [
     "Shape",
     132,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum Shape {\n    /// Under 10 files and 200 changed lines.\n    Tiny,\n    #[default]\n    Dense,\n    /// 100+ files, most of them in groups.\n    SparseHuge,\n    /// Generated, lockfile and huge files carry most of the lines.\n    GeneratedHuge,\n    /// A second or later round.\n    Iterative,\n}"
    ],
    [
     "GroupCount",
     147,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct GroupCount {\n    pub group: Group,\n    pub count: usize,\n    /// Added plus removed lines.\n    pub lines: u64,\n    /// Every file's reason is trusted.\n    pub trusted: bool,\n    /// The first file's reason.\n    pub reason: String,\n}"
    ],
    [
     "TestOff",
     160,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct TestOff {\n    pub key: String,\n    pub line: u32,\n    pub marker: String,\n}"
    ],
    [
     "Facts",
     168,
     "#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Facts {\n    pub files: usize,\n    pub lines: u64,\n    /// Files read one by one (Must, Review, Skim).\n    pub real: usize,\n    pub tests: usize,\n    pub tests_added: usize,\n    pub tests_removed: usize,\n    /// Added lines in tests that skip, focus or ignore a test.\n    pub tests_off: Vec<TestOff>,\n    pub migrations: usize,\n    pub renames: usize,\n    pub binaries: usize,\n    /// Real changes the overview's reading order never mentions (`None` without one).\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub uncited: Option<usize>,\n}"
    ],
    [
     "Triage",
     189,
     "/// What `GET /api/triage` returns.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Triage {\n    pub shape: Shape,\n    pub groups: Vec<GroupCount>,\n    /// In list order.\n    pub items: Vec<Item>,\n    pub facts: Facts,\n}"
    ],
    [
     "Input",
     204,
     "#[derive(Clone, Copy, Debug, Default)]\npub struct Input<'a> {\n    pub files: &'a [FileDiff],\n    /// `<repoId>/<path>` per file.\n    pub keys: &'a [String],\n    /// Rename similarity per file (empty, or parallel to `files`).\n    pub similarity: &'a [Option<u8>],\n    /// Keys whose every change vanishes under `git diff -w`.\n    pub formatting_only: Option<&'a BTreeSet<String>>,\n    /// Keys whose every changed line is part of a block moved unchanged (see\n    /// [`rain_core::moves`]).\n    pub moved_only: Option<&'a BTreeSet<String>>,\n    /// The overview's reading order by key; its presence also makes `Facts::uncited` known.\n    pub rated: Option<&'a BTreeMap<String, Rated>>,\n    /// Keys the overview's ignore globs cover.\n    pub ignored: Option<&'a BTreeSet<String>>,\n    pub round: u32,\n}"
    ],
    [
     "Decided",
     222,
     "struct Decided {\n    group: Group,\n    reason: Reason,\n    risk: Option<RiskLevel>,\n    notes: Vec<String>,\n    real_line: Option<u32>,\n    moved_from: Option<(String, u32)>,\n}"
    ]
   ],
   "rules.rs": [],
   "ws.rs": [
    [
     "Ws",
     15,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct Ws {\n    /// Added plus removed lines.\n    pub changed: u32,\n    /// Changed lines left once whitespace-only pairs are matched (a rewritten line counts once).\n    pub real: u32,\n    /// Removed/added pairs that differ only in whitespace.\n    pub matched: u32,\n    /// Lines of runs that are the same code re-wrapped over other lines, which no pair matched.\n    pub rewrapped: u32,\n    /// Where the first real change is: its new line, else its old line.\n    pub real_line: Option<u32>,\n}"
    ]
   ]
  }
 },
 "rain-ask": {
  "root": "crates/rain-ask",
  "deps": [
   "globset",
   "rain-core"
  ],
  "modules": {
   "excerpt.rs": [],
   "lib.rs": [],
   "prompt.rs": [
    [
     "RepoShas",
     19,
     "#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct RepoShas {\n    pub repo: String,\n    pub base: String,\n    pub target: String,\n}"
    ],
    [
     "Excerpt",
     26,
     "#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub enum Excerpt {\n    #[default]\n    None,\n    /// Diff lines around the anchor; `snapshot` is the text as it was when the thread was posted.\n    Code {\n        path: String,\n        snapshot: Option<String>,\n        diff: Option<String>,\n    },\n    /// The path matched `ask.redact`.\n    Withheld { path: String },\n    /// A Brief section, Map node or note: its title and text.\n    Artifact { title: String, text: String },\n}"
    ],
    [
     "Msg",
     42,
     "#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct Msg {\n    pub author: String,\n    pub body: String,\n}"
    ],
    [
     "PromptCtx",
     48,
     "#[derive(Clone, Debug, Default)]\npub struct PromptCtx<'a> {\n    pub title: String,\n    pub shas: Vec<RepoShas>,\n    pub brief: Option<&'a BriefDoc>,\n    /// The thread's file as `<repo>/<path>` (or the bare path), to pick the `how` sections citing it.\n    pub file: Option<String>,\n    /// The Brief section the question is on.\n    pub section: Option<String>,\n    /// `server/src/x.cs:L27-31`, `Brief › How 2`, …\n    pub location: String,\n    pub excerpt: Excerpt,\n    /// The thread's messages before the question, oldest first.\n    pub earlier: Vec<Msg>,\n    pub question: String,\n}"
    ]
   ],
   "redact.rs": [],
   "runner.rs": [
    [
     "Subs",
     15,
     "/// What `{repos}`, `{port}` and `{session}` stand for in the command template.\n#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct Subs {\n    /// Every repo's top folder; an argument that is exactly `{repos}` becomes one per folder.\n    pub repos: Vec<String>,\n    pub port: Option<u16>,\n    pub session: String,\n}"
    ],
    [
     "Request",
     83,
     "#[derive(Clone, Default)]\npub struct Request {\n    pub argv: Vec<String>,\n    pub cwd: Option<PathBuf>,\n    pub env: Vec<(String, String)>,\n    pub stdin: String,\n    pub timeout: Duration,\n    /// Where stderr is written when the run ends.\n    pub log: Option<PathBuf>,\n    /// Called on the runner's thread once the outcome is ready.\n    pub on_done: Option<Wake>,\n}"
    ],
    [
     "Outcome",
     96,
     "#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct Outcome {\n    pub code: Option<i32>,\n    pub stdout: String,\n    pub stderr: String,\n    pub timed_out: bool,\n    pub cancelled: bool,\n}"
    ],
    [
     "Handle",
     130,
     "pub struct Handle {\n    cancel: Arc<AtomicBool>,\n    rx: Receiver<Outcome>,\n    done: Option<Outcome>,\n}"
    ],
    [
     "Capture",
     259,
     "struct Capture {\n    text: String,\n    exceeded: bool,\n}"
    ],
    [
     "Tree",
     351,
     "/// The child and everything it starts (a `.cmd` launcher's node process included). On Windows\n/// a job object that kills its processes when closed, so they also end if Rain exits; elsewhere\n/// the child's process group.\nstruct Tree {\n    #[cfg(windows)]\n    job: Option<job::Job>,\n    #[cfg(unix)]\n    group: i32,\n}"
    ]
   ]
  }
 },
 "rain-server": {
  "root": "crates/rain-server",
  "deps": [
   "blake3",
   "rain-comments",
   "rain-core",
   "rain-overview",
   "serde",
   "serde_json",
   "tiny_http"
  ],
  "modules": {
   "lib.rs": [
    [
     "ServerOptions",
     35,
     "#[derive(Clone, Debug, Default)]\npub struct ServerOptions {\n    /// First port to try; `Some(0)` lets the OS pick one.\n    pub preferred: Option<u16>,\n    /// Where every mutation is saved; `None` keeps changes in memory only. Its `.lock` sibling\n    /// names this server while it runs.\n    pub session_file: Option<PathBuf>,\n    /// Checkout folder name matched against the overview's `repos[].dir` when `PUT /api/overview`\n    /// names no `self`.\n    pub repo_folder: Option<String>,\n}"
    ],
    [
     "ServerHandle",
     50,
     "/// A running server; dropping it stops accepting requests and removes its lock file.\npub struct ServerHandle {\n    pub port: u16,\n    pub url: String,\n    /// `sessions/<id>.lock` while the server runs; `None` for an in-memory session.\n    pub lock: Option<PathBuf>,\n    /// Another live window holds the session's lock, or the lock could not be taken, so this one\n    /// serves the session but never saves it, and its routes that change the session answer 423.\n    pub read_only: bool,\n    /// Why the lock could not be taken, when that is what made this window read-only.\n    pub lock_error: Option<String>,\n    /// This window's secret, in its handshake and lock file: only a request that sends it in\n    /// [`TOKEN_HEADER`] may queue a question for the window's answerer.\n    pub token: String,\n    servers: Vec<Arc<Server>>,\n    /// Mutations hold a read guard through persistence; shutdown takes the write guard.\n    stopping: Arc<RwLock<bool>>,\n}"
    ],
    [
     "Ctx",
     385,
     "pub(crate) struct Ctx {\n    pub(crate) port: u16,\n    pub(crate) shared: Arc<Shared>,\n    session_file: Option<PathBuf>,\n    pub(crate) repo_folder: Option<String>,\n    pub(crate) lock: Option<PathBuf>,\n    in_flight: AtomicUsize,\n    token: String,\n    /// Why the session can't be changed here: another window holds it, or its lock couldn't be taken.\n    pub(crate) read_only: Option<String>,\n    stopping: Arc<RwLock<bool>>,\n}"
    ],
    [
     "Slot",
     399,
     "/// One of [`MAX_IN_FLIGHT`] request threads; given back on drop.\nstruct Slot(Arc<Ctx>);"
    ],
    [
     "Req",
     418,
     "/// One parsed request, as every route module sees it.\npub(crate) struct Req<'a> {\n    operation: Option<mutation::Operation>,\n    pub(crate) method: &'a Method,\n    pub(crate) path: &'a str,\n    pub(crate) query: &'a BTreeMap<String, String>,\n    pub(crate) body: &'a str,\n    /// The body was sent as `text/markdown` (only `PUT /api/brief` takes it).\n    pub(crate) markdown: bool,\n    /// The request carried this window's token.\n    pub(crate) trusted: bool,\n}"
    ],
    [
     "Reply",
     441,
     "pub(crate) struct Reply {\n    pub(crate) status: u16,\n    pub(crate) content_type: &'static str,\n    pub(crate) body: String,\n}"
    ]
   ],
   "mutation.rs": [
    [
     "Operation",
     10,
     "pub(super) struct Operation {\n    key: String,\n    fingerprint: String,\n}"
    ]
   ],
   "routes/brief.rs": [],
   "routes/compat.rs": [
    [
     "ImportReply",
     111,
     "#[derive(Serialize)]\n#[serde(rename_all = \"camelCase\")]\nstruct ImportReply {\n    success: bool,\n    changed: bool,\n    count: usize,\n    import_id: String,\n    warnings: Vec<String>,\n}"
    ],
    [
     "PostReply",
     161,
     "#[derive(Serialize)]\nstruct PostReply<'a> {\n    success: bool,\n    merged: bool,\n    version: u64,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    threads: Option<&'a [Thread]>,\n    #[serde(skip_serializing_if = \"Vec::is_empty\")]\n    conflicts: Vec<String>,\n}"
    ]
   ],
   "routes/events.rs": [],
   "routes/lifecycle.rs": [],
   "routes/lock.rs": [
    [
     "Lock",
     17,
     "#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Lock {\n    pub port: u16,\n    pub pid: u32,\n    pub started_at: String,\n    /// The window's token (see `ServerHandle::token`); never served by `GET /api/lock`.\n    #[serde(default, skip_serializing_if = \"Option::is_none\")]\n    pub token: Option<String>,\n}"
    ],
    [
     "Health",
     191,
     "enum Health {\n    /// Rain answered with this pid.\n    Pid(u32),\n    /// Nothing accepts a connection on the port.\n    Closed,\n    /// Something answered, but not as Rain.\n    Other,\n    /// Connected, but no full reply in time: a busy window, or a stuck listener.\n    Silent,\n}"
    ]
   ],
   "routes/mod.rs": [],
   "routes/next.rs": [],
   "routes/notes.rs": [],
   "routes/overview.rs": [
    [
     "OverviewState",
     28,
     "#[derive(Serialize)]\n#[serde(rename_all = \"camelCase\")]\nstruct OverviewState<'a> {\n    version: u64,\n    overview: &'a OverviewDocument,\n    self_repo: Option<&'a str>,\n    links: &'a BTreeMap<String, String>,\n    targets: Vec<RenderTarget>,\n    default_target: Option<RenderTarget>,\n    coverage: OverviewCoverage,\n    coverage_by_repo: Vec<OverviewCoverage>,\n    diff_loaded: bool,\n}"
    ]
   ],
   "routes/presence.rs": [],
   "routes/review.rs": [],
   "routes/state.rs": [],
   "routes/triage.rs": []
  }
 },
 "rain-cli": {
  "root": "crates/rain-cli",
  "deps": [
   "clap",
   "rain-app",
   "rain-comments",
   "rain-core",
   "rain-overview",
   "rain-server",
   "serde",
   "serde_json",
   "ureq"
  ],
  "modules": {
   "args.rs": [
    [
     "Cli",
     16,
     "pub struct Cli {\n    #[command(subcommand)]\n    pub command: Option<Sub>,\n    #[command(flatten)]\n    pub open: OpenArgs,\n}"
    ],
    [
     "OpenArgs",
     24,
     "#[derive(Debug, Default, Clone, PartialEq, Eq, Args)]\npub struct OpenArgs {\n    /// Revision to review: a commit-ish, or `.` (all uncommitted), `working` (unstaged), `staged`.\n    pub target: Option<String>,\n    /// Revision to compare with; defaults to the target's parent (`HEAD` for `.`/`staged`).\n    pub base: Option<String>,\n    /// Diff against `git merge-base <target> <base>`.\n    #[arg(long)]\n    pub merge_base: bool,\n    /// A repository to show (repeat for one window over several repos); default: the current directory.\n    #[arg(long = \"repo\", value_name = \"DIR\")]\n    pub repos: Vec<PathBuf>,\n    /// Session name; its threads and viewed state persist in `%LOCALAPPDATA%\\Rain\\sessions\\<name>.json`.\n    /// Default: `<repo folder>-<branch or target>-<hash>`, one per checkout and diff (a session saved\n    /// under the older name without the hash is kept). A window already serving it is reused.\n    #[arg(long)]\n    pub session: Option<String>,\n    /// Reopen the most recently used session with the repos and revisions it was opened with.\n    #[arg(long, conflicts_with_all = [\"target\", \"base\", \"repos\", \"session\", \"fixture\", \"merge_base\", \"include_untracked\"])]\n    pub last: bool,\n    /// Preferred port for the comment routes (the next free one is used when taken).\n    #[arg(long)]\n    pub port: Option<u16>,\n    /// Start in the background, print `{\"port\",\"url\",\"pid\"}` and exit.\n    #[arg(long)]\n    pub background: bool,\n    /// Comment import JSON (object or array), or `@file` holding it. Repeatable.\n    #[arg(long = \"comment\", value_name = \"JSON|@FILE\")]\n    pub comments: Vec<String>,\n    /// Overview document (difit-overview/v1) to load at start.\n    #[arg(long, value_name = \"FILE\")]\n    pub overview: Option<PathBuf>,\n    /// Show untracked files as added.\n    #[arg(long)]\n    pub include_untracked: bool,\n    /// Hide whitespace-only changes; files left with none are tagged formatting-only.\n    #[arg(long, overrides_with = \"no_ignore_whitespace\")]\n    pub ignore_whitespace: bool,\n    /// Show whitespace-only changes (default, as difit).\n    #[arg(long, overrides_with = \"ignore_whitespace\")]\n    pub no_ignore_whitespace: bool,\n    /// Context lines around each change.\n    #[arg(long, default_value_t = 3)]\n    pub context: u32,\n    /// Start with an empty session instead of the saved one.\n    #[arg(long)]\n    pub clean: bool,\n    /// Open at `<repo>/<path>:<line>`.\n    #[arg(long, value_name = \"REPO/PATH:LINE\")]\n    pub goto: Option<String>,\n    /// Show this `.patch` instead of running git.\n    #[arg(long, value_name = \"PATCH\")]\n    pub fixture: Option<PathBuf>,\n    /// Accepted for difit compatibility; Rain always keeps running until its window closes.\n    #[arg(long, hide = true)]\n    pub keep_alive: bool,\n    /// Accepted for difit compatibility; there is no browser to open.\n    #[arg(long = \"no-open\", hide = true)]\n    pub no_open: bool,\n}"
    ],
    [
     "Conn",
     92,
     "/// Which running Rain a subcommand talks to.\n#[derive(Debug, Default, Clone, PartialEq, Eq, Args)]\npub struct Conn {\n    /// Port of the running Rain; wins over `--session`. Default: `RAIN_PORT`.\n    #[arg(long)]\n    pub port: Option<u16>,\n    /// Session of the running Rain; its port comes from `sessions/<id>.lock`. Default: `RAIN_SESSION`.\n    #[arg(long, value_name = \"ID\")]\n    pub session: Option<String>,\n}"
    ],
    [
     "Sub",
     102,
     "#[derive(Debug, Subcommand)]\npub enum Sub {\n    /// Open a window, as the bare form does (`rain open --last`, `rain open HEAD --session X`).\n    Open(OpenArgs),\n    /// Add, read, answer or settle comments on a running Rain.\n    Comment {\n        #[command(subcommand)]\n        cmd: CommentCmd,\n    },\n    /// Push, read or check an overview document.\n    Overview {\n        #[command(subcommand)]\n        cmd: OverviewCmd,\n    },\n    /// Add, list or remove agent notes (story, file and line notes; never part of comment readback).\n    Note {\n        #[command(subcommand)]\n        cmd: NoteCmd,\n    },\n    /// Push, read or check the Brief (intent, how, invariants, tour).\n    Brief {\n        #[command(subcommand)]\n        cmd: BriefCmd,\n    },\n    /// Read finished review rounds.\n    Review {\n        #[command(subcommand)]\n        cmd: ReviewCmd,\n    },\n    /// Scroll the open window to a file, line or thread.\n    Goto {\n        /// `<repo>/<path>[:<line>]` (repo prefix in multi-repo windows).\n        #[arg(value_name = \"REPO/PATH[:LINE]\", required_unless_present = \"thread\", conflicts_with = \"thread\")]\n        spec: Option<String>,\n        #[arg(long, value_name = \"THREAD_ID\")]\n        thread: Option<String>,\n        /// Side of the line in `spec`.\n        #[arg(long, value_enum)]\n        side: Option<SideArg>,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Spotlight a range in the reader (the rest dims), optionally as step i of n of a walkthrough.\n    Highlight {\n        /// `<repo>/<path>:<a>-<b>` or `<repo>/<path>:<line>`.\n        #[arg(value_name = \"REPO/PATH:A-B\", value_parser = parse_range_spec)]\n        spec: (String, (u32, u32)),\n        #[arg(long, value_enum)]\n        side: Option<SideArg>,\n        /// One line shown with the spotlight.\n        #[arg(long)]\n        caption: Option<String>,\n        /// `i/n`: this range is step i of a walkthrough of n.\n        #[arg(long, value_name = \"I/N\", value_parser = parse_step)]\n        step: Option<(u32, u32)>,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Wait for typed session events (replies, questions to answer, state changes…); exit 2 when\n    /// the timeout passes with none.\n    Watch(WatchArgs),\n    /// Print what waits on the agent, in the order to take it up (questions, replies, claimed\n    /// questions, the last verdict, the brief); changes nothing; exit 2 when nothing waits.\n    Next {\n        #[arg(long, value_enum, default_value_t = Format::Text)]\n        format: Format,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Print the triage: groups, reasons, facts and the one reading order.\n    Triage {\n        #[arg(long, value_enum, default_value_t = Format::Text)]\n        format: Format,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Print where the reviewer is (file, line, selection, mode, viewed files, round, place).\n    State {\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Say what the agent is doing; the window shows it in the presence dot.\n    Presence {\n        #[arg(value_enum)]\n        state: PresenceArg,\n        /// The thread or file it is working on.\n        #[arg(long, value_name = \"ID\")]\n        on: Option<String>,\n        #[arg(long)]\n        reason: Option<String>,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Reload the diff in the open window, keeping the reader's place.\n    Reload {\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Save and close the open window; waits until its process is gone.\n    Close {\n        /// Seconds to wait for the process to end.\n        #[arg(long, default_value_t = 15)]\n        timeout: u64,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Print the running instance's health JSON (session, repos, counts, shas, agent, asks, lock).\n    Health {\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Print the version.\n    Version,\n}"
    ],
    [
     "WatchArgs",
     217,
     "#[derive(Debug, Clone, PartialEq, Eq, Args)]\npub struct WatchArgs {\n    /// `agent`: the caller is the attached agent (keeps its presence alive) and its own events are left out.\n    #[arg(long = \"for\", value_enum, value_name = \"WHO\")]\n    pub for_who: Option<Audience>,\n    /// Comma-separated event kinds; default: every kind.\n    #[arg(long, value_name = \"KIND,…\", value_delimiter = ',', value_enum)]\n    pub kinds: Vec<EventArg>,\n    /// The `seq` last seen; default: the newest now, so the next event returns.\n    #[arg(long)]\n    pub since: Option<u64>,\n    /// Leave out events by this author (with `--for agent` the default is `claude`).\n    #[arg(long)]\n    pub author: Option<String>,\n    /// Seconds to wait (the server caps it at 60).\n    #[arg(long, default_value_t = 25)]\n    pub timeout: u64,\n    #[arg(long, value_enum, default_value_t = Format::Json)]\n    pub format: Format,\n    #[command(flatten)]\n    pub conn: Conn,\n}"
    ],
    [
     "Audience",
     240,
     "#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]\npub enum Audience {\n    Agent,\n}"
    ],
    [
     "EventArg",
     245,
     "#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]\npub enum EventArg {\n    Thread,\n    Reply,\n    Disposition,\n    State,\n    Viewed,\n    Ask,\n    Answer,\n    Submitted,\n    Reload,\n    Presence,\n    Brief,\n    Notes,\n    Overview,\n    BriefMissing,\n}"
    ],
    [
     "PresenceArg",
     263,
     "#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]\npub enum PresenceArg {\n    Idle,\n    Working,\n    Blocked,\n    Done,\n    Failed,\n    Offline,\n}"
    ],
    [
     "Format",
     273,
     "#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]\npub enum Format {\n    Text,\n    Json,\n}"
    ],
    [
     "SideArg",
     279,
     "#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]\npub enum SideArg {\n    Old,\n    New,\n}"
    ],
    [
     "StateArg",
     294,
     "#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]\npub enum StateArg {\n    Open,\n    Addressed,\n    Resolved,\n    Dismissed,\n}"
    ],
    [
     "ReasonArg",
     302,
     "#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]\npub enum ReasonArg {\n    FalsePositive,\n    OutOfScope,\n    Style,\n    Duplicate,\n    Other,\n}"
    ],
    [
     "KindArg",
     311,
     "#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]\npub enum KindArg {\n    Comment,\n    Issue,\n    Question,\n    Nit,\n    Suggestion,\n    Praise,\n}"
    ],
    [
     "CommentCmd",
     326,
     "#[derive(Debug, Subcommand)]\npub enum CommentCmd {\n    /// Add threads: comment import JSON (object or array, as text, `@file` or stdin), or one thread\n    /// from `--body` with `--file`/`--line`, `--file-level` or `--pr-level`.\n    Add(CommentAdd),\n    /// Print the open threads (text for a prompt, or JSON); `--all` adds settled ones.\n    Get {\n        #[arg(long, value_enum, default_value_t = Format::Text)]\n        format: Format,\n        /// Only threads of this repo id.\n        #[arg(long)]\n        repo: Option<String>,\n        /// Also resolved, dismissed and addressed threads.\n        #[arg(long)]\n        all: bool,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Reply to a thread, by id or by the file and line it is anchored on.\n    Reply {\n        #[arg(long, value_name = \"THREAD_ID\", required_unless_present = \"file\", conflicts_with = \"file\")]\n        thread: Option<String>,\n        /// `<repo>/<path>` of the thread (joins the newest thread anchored at exactly that line or range).\n        #[arg(long, value_name = \"REPO/PATH\", requires = \"at\")]\n        file: Option<String>,\n        #[arg(long, requires = \"file\", group = \"at\")]\n        line: Option<u32>,\n        #[arg(long, value_name = \"A-B\", requires = \"file\", group = \"at\", value_parser = parse_lines)]\n        lines: Option<(u32, u32)>,\n        #[arg(long, value_enum, requires = \"at\")]\n        side: Option<SideArg>,\n        /// Reply text, `@file` holding it, or nothing to read stdin.\n        #[arg(long, value_name = \"TEXT|@FILE\")]\n        body: Option<String>,\n        #[arg(long, default_value = \"claude\")]\n        author: String,\n        /// Repo id `--file` is relative to (instead of a `<repo>/` prefix).\n        #[arg(long)]\n        repo: Option<String>,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Claim a question for the attached agent, so the launcher holds off it until you reply\n    /// (or `ask.timeoutSec` passes); `--release` gives it back.\n    Claim {\n        #[arg(long, value_name = \"THREAD_ID\")]\n        thread: String,\n        #[arg(long)]\n        release: bool,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Set a thread's state: `addressed` (with the fixing `--sha`), `resolved`, `dismissed`\n    /// (with a `--reason`) or `open` again.\n    SetState {\n        #[arg(value_name = \"THREAD_ID\")]\n        id: String,\n        #[arg(value_enum)]\n        state: StateArg,\n        /// The commit that addresses it.\n        #[arg(long)]\n        sha: Option<String>,\n        /// Why it is dismissed (required for `dismissed`).\n        #[arg(long, value_enum, required_if_eq(\"state\", \"dismissed\"))]\n        reason: Option<ReasonArg>,\n        #[arg(long, default_value = \"claude\")]\n        author: String,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Resolve threads by id, or every thread whose anchor covers a file line (kept, with\n    /// `state: resolved`; `comment get --all` still shows them).\n    #[command(alias = \"remove\")]\n    Resolve {\n        #[arg(value_name = \"THREAD_ID\", required_unless_present = \"file\", conflicts_with = \"file\")]\n        ids: Vec<String>,\n        #[arg(long, value_name = \"REPO/PATH\", requires = \"line\")]\n        file: Option<String>,\n        #[arg(long, requires = \"file\")]\n        line: Option<u32>,\n        #[arg(long, value_enum, requires = \"line\")]\n        side: Option<SideArg>,\n        /// Repo id `--file` is relative to.\n        #[arg(long)]\n        repo: Option<String>,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Wait until the session changes, then print every open thread and note (the round-2 shape;\n    /// `rain watch` prints typed events instead); exit 2 when the timeout passes with no change.\n    Wait {\n        /// The `version` last seen; default: the version now, so the next change returns.\n        #[arg(long)]\n        since: Option<u64>,\n        /// Seconds to wait (the server caps it at 60).\n        #[arg(long, default_value_t = 25)]\n        timeout: u64,\n        #[arg(long, value_enum, default_value_t = Format::Json)]\n        format: Format,\n        #[command(flatten)]\n        conn: Conn,\n    },\n}"
    ],
    [
     "CommentAdd",
     432,
     "#[derive(Debug, Clone, PartialEq, Eq, Args)]\n#[command(group(ArgGroup::new(\"at\").args([\"line\", \"lines\"])))]\n#[command(group(ArgGroup::new(\"level\").args([\"file_level\", \"pr_level\"])))]\npub struct CommentAdd {\n    /// Import JSON (object or array) or `@file` holding it; left out with no `--body`: stdin.\n    #[arg(value_name = \"JSON|@FILE\", conflicts_with = \"body\")]\n    pub json: Option<String>,\n    /// Repo id the threads belong to (multi-repo sessions).\n    #[arg(long)]\n    pub repo: Option<String>,\n    /// The kind of every thread that names none.\n    #[arg(long, value_enum)]\n    pub kind: Option<KindArg>,\n    /// About the whole file, not a line (shown under the file header).\n    #[arg(long)]\n    pub file_level: bool,\n    /// About the whole change (top of the Conversation).\n    #[arg(long, conflicts_with_all = [\"file\", \"line\", \"lines\", \"side\"])]\n    pub pr_level: bool,\n    /// One thread's text, or `@file` holding it.\n    #[arg(long, value_name = \"TEXT|@FILE\")]\n    pub body: Option<String>,\n    /// `<repo>/<path>` of that thread.\n    #[arg(long, value_name = \"REPO/PATH\", requires = \"body\")]\n    pub file: Option<String>,\n    #[arg(long, requires = \"file\", conflicts_with = \"file_level\")]\n    pub line: Option<u32>,\n    #[arg(long, value_name = \"A-B\", requires = \"file\", conflicts_with = \"file_level\", value_parser = parse_lines)]\n    pub lines: Option<(u32, u32)>,\n    #[arg(long, value_enum, requires = \"at\")]\n    pub side: Option<SideArg>,\n    /// Author of every thread that names none; an empty author is the reviewer.\n    #[arg(long, default_value = \"claude\")]\n    pub author: String,\n    #[command(flatten)]\n    pub conn: Conn,\n}"
    ],
    [
     "NoteCmd",
     468,
     "#[derive(Debug, Subcommand)]\npub enum NoteCmd {\n    /// Add a story, file or line note (or a JSON batch); the window shows it at once.\n    Add(NoteAdd),\n    /// Print the notes (stored ones, then the overview's).\n    List {\n        #[arg(long, value_enum, default_value_t = Format::Text)]\n        format: Format,\n        /// Only the file and line notes of `<repo>/<path>`.\n        #[arg(long, value_name = \"REPO/PATH\", conflicts_with = \"story\")]\n        file: Option<String>,\n        /// Only story notes.\n        #[arg(long)]\n        story: bool,\n        #[arg(long)]\n        repo: Option<String>,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Remove notes by id.\n    Remove {\n        #[arg(required = true, value_name = \"NOTE_ID\")]\n        ids: Vec<String>,\n        #[command(flatten)]\n        conn: Conn,\n    },\n}"
    ],
    [
     "NoteAdd",
     498,
     "#[derive(Debug, Clone, PartialEq, Eq, Args)]\n#[command(group(ArgGroup::new(\"target\").required(true).args([\"story\", \"file\", \"json\"])))]\n#[command(group(ArgGroup::new(\"at\").args([\"line\", \"lines\"])))]\npub struct NoteAdd {\n    #[command(flatten)]\n    pub conn: Conn,\n    /// A note about the whole change.\n    #[arg(long)]\n    pub story: bool,\n    /// A note about `<repo>/<path>` (with `--line`/`--lines`: about those lines).\n    #[arg(long, value_name = \"REPO/PATH\")]\n    pub file: Option<String>,\n    #[arg(long, requires = \"file\", conflicts_with = \"story\")]\n    pub line: Option<u32>,\n    #[arg(long, value_name = \"A-B\", requires = \"file\", conflicts_with = \"story\", value_parser = parse_lines)]\n    pub lines: Option<(u32, u32)>,\n    #[arg(long, value_enum, requires = \"at\")]\n    pub side: Option<SideArg>,\n    /// Markdown text, `@file` holding it, or nothing to read stdin.\n    #[arg(long, value_name = \"TEXT|@FILE\", conflicts_with = \"json\")]\n    pub body: Option<String>,\n    #[arg(long, conflicts_with = \"json\")]\n    pub title: Option<String>,\n    /// Defaults to `claude`.\n    #[arg(long, conflicts_with = \"json\")]\n    pub author: Option<String>,\n    /// Update the note with this id instead of adding one.\n    #[arg(long, conflicts_with = \"json\")]\n    pub id: Option<String>,\n    /// Note JSON (object or array) or `@file` holding it.\n    #[arg(long, value_name = \"JSON|@FILE\")]\n    pub json: Option<String>,\n    /// Drop existing notes of the same kind, file and author first.\n    #[arg(long)]\n    pub replace: bool,\n    /// Repo id the paths are relative to (instead of a `<repo>/` prefix).\n    #[arg(long)]\n    pub repo: Option<String>,\n}"
    ],
    [
     "BriefCmd",
     536,
     "#[derive(Debug, Subcommand)]\npub enum BriefCmd {\n    /// Load a Brief (`rain-brief/v1` JSON, a Markdown Brief, a `.md` file, `@file` holding either,\n    /// or stdin) into a running Rain.\n    Set {\n        #[arg(value_name = \"JSON|FILE.md|@FILE\")]\n        brief: Option<String>,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Print the Brief, its version, whether it is stale and its check.\n    Get {\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Print what the Brief gets wrong against the loaded diff; exit 1 when anything is.\n    Check {\n        #[arg(long, value_enum, default_value_t = Format::Text)]\n        format: Format,\n        #[command(flatten)]\n        conn: Conn,\n    },\n}"
    ],
    [
     "ReviewCmd",
     560,
     "#[derive(Debug, Subcommand)]\npub enum ReviewCmd {\n    /// Print the finished rounds (verdict, summary, shas, dispositions, open questions), or one.\n    Get {\n        #[arg(long, value_name = \"N\")]\n        round: Option<u32>,\n        #[arg(long, value_enum, default_value_t = Format::Json)]\n        format: Format,\n        #[command(flatten)]\n        conn: Conn,\n    },\n}"
    ],
    [
     "OverviewCmd",
     611,
     "#[derive(Debug, Subcommand)]\npub enum OverviewCmd {\n    /// Load an overview into a running Rain.\n    Set {\n        file: PathBuf,\n        /// Repo id this instance serves (overrides the folder match).\n        #[arg(long = \"self\", value_name = \"REPO_ID\")]\n        self_repo: Option<String>,\n        /// Base URL of the instance serving another repo (repeatable).\n        #[arg(long = \"link\", value_name = \"REPO_ID=URL\", value_parser = parse_link)]\n        links: Vec<(String, String)>,\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Print the overview state of a running Rain.\n    Get {\n        #[command(flatten)]\n        conn: Conn,\n    },\n    /// Check an overview file without a running Rain.\n    Validate { file: PathBuf },\n    /// Draw every view of an overview file to PNGs, dark and light, without a window.\n    Render {\n        file: PathBuf,\n        /// Folder for the PNGs (created when missing).\n        #[arg(long)]\n        out: PathBuf,\n        /// Image size in points, `WIDTHxHEIGHT`.\n        #[arg(long, default_value = \"1600x1000\", value_parser = parse_size)]\n        size: (u32, u32),\n    },\n}"
    ]
   ],
   "background.rs": [],
   "client.rs": [
    [
     "Fail",
     19,
     "enum Fail {\n    Connect,\n    Other(String),\n}"
    ],
    [
     "Http",
     24,
     "struct Http {\n    port: u16,\n    agent: Agent,\n    /// The window's token from its lock file, looked up on the first write.\n    token: std::cell::OnceCell<String>,\n}"
    ],
    [
     "Lines",
     314,
     "/// The lines a thread hangs on: `--line N` or `--lines A-B`.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Lines {\n    One(u32),\n    Range(u32, u32),\n}"
    ]
   ],
   "exit_log.rs": [],
   "github.rs": [
    [
     "PrRef",
     15,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct PrRef {\n    pub owner: String,\n    pub repo: String,\n    pub number: u64,\n}"
    ]
   ],
   "launch.rs": [],
   "lib.rs": [],
   "passthrough.rs": [
    [
     "RuneArgs",
     46,
     "#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct RuneArgs {\n    pub args: Vec<String>,\n    /// Rune renders offscreen or replays a script instead of opening a window (`Args::headless`).\n    pub headless: bool,\n}"
    ]
   ],
   "sessions.rs": [
    [
     "LaunchRecord",
     58,
     "/// How a session was opened, so `open --last` can open it the same way.\n#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct LaunchRecord {\n    pub session: String,\n    pub repos: Vec<PathBuf>,\n    pub target: String,\n    pub base: String,\n    pub merge_base: bool,\n    pub include_untracked: bool,\n    pub ignore_whitespace: bool,\n    pub context: Option<u32>,\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub fixture: Option<PathBuf>,\n}"
    ]
   ]
  }
 },
 "rain-app": {
  "root": "crates/rain-app",
  "deps": [
   "memchr",
   "rain-ask",
   "rain-comments",
   "rain-core",
   "rain-diagram",
   "rain-diffview",
   "rain-git",
   "rain-lab",
   "rain-overview",
   "rain-syntax",
   "rain-tree",
   "rain-triage",
   "regex",
   "rune",
   "rune-kit",
   "serde",
   "serde_json",
   "ureq"
  ],
  "modules": {
   "app/ask.rs": [
    [
     "Phase",
     33,
     "enum Phase {\n    /// An idle attached agent has until then to start on it; `None` while it waits behind a\n    /// question the agent still has.\n    Handoff {\n        until: Option<Instant>,\n    },\n    /// The attached agent said it is working on it.\n    Attached,\n    /// Waiting for a launcher slot.\n    Waiting,\n    /// No launcher configured and nobody attached: waits for an agent to reply.\n    NoAnswerer,\n    Running {\n        job: Box<dyn Job>,\n    },\n}"
    ],
    [
     "Pending",
     50,
     "struct Pending {\n    thread: String,\n    question: String,\n    phase: Phase,\n    /// When the agent's hold on it began: queued for it, or claimed by it.\n    since: Instant,\n    /// A follow-up asked while this one ran: asked once it ends.\n    again: Option<String>,\n}"
    ],
    [
     "OwnPresence",
     61,
     "/// The launcher's own presence while it runs, and what was there before it.\nstruct OwnPresence {\n    mine: Presence,\n    before: Presence,\n}"
    ],
    [
     "AskState",
     66,
     "pub struct AskState {\n    spawner: Option<Spawner>,\n    pending: Vec<Pending>,\n    seq: u64,\n    started: bool,\n    own: Option<OwnPresence>,\n    counts: AskCounts,\n}"
    ],
    [
     "AskItem",
     1066,
     "/// Palette rows for the ask settings; `query` lets `ask command: …` set the command.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub enum AskItem {\n    Allow,\n    Toggle,\n    Prefer,\n    Timeout(u64),\n    EditCommand,\n    SetCommand(String),\n}"
    ]
   ],
   "app/avatars.rs": [
    [
     "Got",
     24,
     "enum Got {\n    Me(Option<String>),\n    Picture(usize, String, Option<Vec<u8>>),\n}"
    ],
    [
     "Slot",
     29,
     "enum Slot {\n    Asked,\n    Ready(Image),\n    Missing,\n}"
    ],
    [
     "Worker",
     35,
     "struct Worker {\n    send: SyncSender<String>,\n    busy: bool,\n}"
    ],
    [
     "Avatars",
     40,
     "pub struct Avatars {\n    on: bool,\n    dir: PathBuf,\n    me: Option<String>,\n    cache: Option<ImageCache>,\n    slots: RefCell<HashMap<String, (Slot, u64)>>,\n    workers: RefCell<Vec<Worker>>,\n    frame: u64,\n    tx: Sender<Got>,\n    rx: Receiver<Got>,\n    wake: Option<Waker>,\n}"
    ]
   ],
   "app/board.rs": [
    [
     "Row",
     123,
     "/// One row of the list's scrolling part (Waiting on you is drawn below it).\n#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Row {\n    Header(u8),\n    /// A change group's sub-heading inside Changes.\n    Sub(Group),\n    /// A file, by full-list index.\n    File(usize),\n    /// An accepted group in Done, by index into the session's `accepted`.\n    Accepted(usize),\n    /// A file of an opened accepted group, by full-list index.\n    AcceptedFile(usize),\n}"
    ],
    [
     "Listing",
     138,
     "/// The list as drawn: its rows, and per section the files the filter shows and those an\n/// Accept would mark.\n#[derive(Clone, Debug, Default, PartialEq)]\npub struct Listing {\n    pub rows: Vec<Row>,\n    pub shown: [usize; 12],\n    pub acceptable: [usize; 12],\n    /// Whether the section has any file at all, filter or not.\n    pub present: [bool; 12],\n    /// Per change group (as [`CHANGE_GROUPS`]), the files the filter shows.\n    pub changes: [usize; 3],\n    /// Folded group sections, drawn under the scrolling rows so they and their Accept always show.\n    pub footer: Vec<u8>,\n    /// [`App::list_order`] as of this listing.\n    pub order: Vec<usize>,\n    pub version: u64,\n}"
    ],
    [
     "Pick",
     155,
     "/// What file-at-a-time shows.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub enum Pick {\n    /// Counts and the Accept row, before anything is chosen.\n    #[default]\n    Landing,\n    File(usize),\n    Group(Group),\n}"
    ],
    [
     "BoardState",
     164,
     "#[derive(Default)]\npub struct BoardState {\n    /// Triage's items in list order.\n    pub items: Vec<Item>,\n    /// Per full-list file, its item.\n    item_of: Vec<Option<usize>>,\n    /// Changes drawn as the folder tree instead of by group.\n    pub folders: bool,\n    /// File-at-a-time's one-file diff (empty for a card).\n    pub single: Option<Subset>,\n    pub pick: Pick,\n    /// The picked file's key, which a reload re-finds.\n    pick_key: Option<String>,\n    back: Vec<String>,\n    forward: Vec<String>,\n    /// The accept snackbar's text and when it appeared.\n    pub snack: Option<(String, Instant)>,\n    /// Accepted groups in Done opened to list their files, by index into `accepted`.\n    pub open_accepted: BTreeSet<usize>,\n    cache: RefCell<Option<(u64, Arc<Listing>)>>,\n}"
    ]
   ],
   "app/brief.rs": [
    [
     "ArtifactDraft",
     35,
     "/// An open composer on an artifact: what it targets and the title it shows (`Brief › How 2`).\n#[derive(Clone, Debug, PartialEq)]\npub struct ArtifactDraft {\n    pub target: Target,\n    pub title: String,\n    pub mode: ComposerMode,\n}"
    ],
    [
     "OverviewDepth",
     43,
     "/// How much of the review narrative is shown in the Overview.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub enum OverviewDepth {\n    #[default]\n    Brief,\n    Detailed,\n}"
    ],
    [
     "BriefState",
     77,
     "#[derive(Default)]\npub struct BriefState {\n    /// The section `c` and `?` act on, while the reader's cursor and selection stay where they\n    /// were when it was focused.\n    pub focus: Option<String>,\n    focus_at: Option<ReaderSpot>,\n    pub show_not_covered: bool,\n    pub depth: OverviewDepth,\n    /// Vertical offset in points to restore after expanding a diagram.\n    pub map_return_scroll: Option<f32>,\n    pub composer: Option<ArtifactDraft>,\n    pub edit: TextEdit,\n    pub facts: Facts,\n    pub groups: Vec<GroupCount>,\n    /// Files a brief need not cite: moves, formatting-only, generated, lockfiles, huge, binary.\n    pub noise: BTreeSet<String>,\n    /// `None` until the first load picks one.\n    pub tab: Option<ReaderTab>,\n    pub peek: PeekState,\n    /// `(section id, selected text)` of the last text selection in an Overview section body.\n    pub selection: Option<(String, String)>,\n    /// The section a right-click opened its menu on, and where, in window points.\n    pub menu: Option<(String, (f32, f32))>,\n    /// The section under the pointer, which shows its Comment / Ask.\n    pub hover_section: Option<String>,\n    /// The next pending jump puts the reader back after a reload: it keeps the tab.\n    pub(crate) restore_tab: bool,\n    /// The attached agent was asked for a brief that has not arrived yet.\n    pub asked: bool,\n    /// When the `brief-missing` nudge's clock started: an agent first seen attached, or the\n    /// last ask for a brief, which the nudge never follows sooner than its full wait.\n    nudge_from: Option<Instant>,\n    /// The nudge went out, or a brief arrived: it never goes out (again).\n    nudged: bool,\n    /// Lines each file shows, from the last load.\n    shown: Arc<Shown>,\n    /// [`App::brief_check`] at one Brief revision. A new diff also clears the cache.\n    check: RefCell<Option<(u64, Rc<BriefCheck>)>>,\n}"
    ]
   ],
   "app/chapters.rs": [
    [
     "Subset",
     13,
     "/// A diff over some of the files, in the given order.\npub struct Subset {\n    pub diff: DiffState,\n    /// Full-list index of each of `diff`'s files.\n    pub files: Vec<usize>,\n}"
    ]
   ],
   "app/comments.rs": [],
   "app/composer.rs": [
    [
     "ArtifactComposer",
     24,
     "/// A composer on the Brief, a Map node, a note or the whole change: the title it shows and the\n/// thread it will start.\n#[derive(Clone, Debug, PartialEq)]\npub struct ArtifactComposer {\n    pub title: String,\n    pub file_path: String,\n    pub target: Target,\n}"
    ],
    [
     "ComposerUi",
     31,
     "#[derive(Clone, Debug, Default)]\npub struct ComposerUi {\n    pub mode: ComposerMode,\n    pub kind: ThreadKind,\n    pub blocking: bool,\n    pub kind_menu: bool,\n    /// The editor and its Markdown preview are expanded.\n    pub expanded: bool,\n    /// Last measured inline editor height, in points. An open editor starts unmeasured.\n    pub(crate) height: Option<f32>,\n    /// Open on an artifact rather than a line.\n    pub artifact: Option<ArtifactComposer>,\n    /// The new inline thread that took the editor's place under a line.\n    pub(crate) posted: Option<String>,\n    /// The thread whose dismiss reasons are showing.\n    pub dismissing: Option<String>,\n    pub hovered: Option<String>,\n    /// Files whose re-anchor strip is folded.\n    pub folded_strips: BTreeSet<usize>,\n    pub sel: SelectionUi,\n}"
    ],
    [
     "SelectionUi",
     54,
     "/// The mouse paths onto a selection in the diff: its toolbar and the right-click menu.\n#[derive(Clone, Debug, Default)]\npub struct SelectionUi {\n    /// The toolbar shows while the diff has the span or lines it was raised for.\n    pub toolbar: bool,\n    /// Where a right-click on the diff opened the menu, in window points.\n    pub menu: Option<(f32, f32)>,\n    /// A text selection a scene asks for: the active diff's file, the line and its byte range.\n    pub pending: Option<(usize, LineRef, Range<usize>)>,\n    /// What a scene does with that selection once the toolbar has been placed.\n    pub later: Option<Later>,\n    /// The middle of the selection's last box, in window points, for the context menu scene.\n    pub seen: Cell<Option<(f32, f32)>>,\n}"
    ],
    [
     "Later",
     69,
     "/// A scene's next step on its selection: Comment or Ask from the toolbar, or a right-click.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub enum Later {\n    Compose(ComposerMode),\n    Menu,\n}"
    ]
   ],
   "app/conversation.rs": [
    [
     "Section",
     24,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]\npub enum Section {\n    Waiting,\n    Addressed,\n    Yours,\n    Orphaned,\n    Settled,\n}"
    ],
    [
     "ConvFilter",
     106,
     "/// The overlay's filter chips; all off shows everything.\n#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct ConvFilter {\n    pub waiting: bool,\n    pub agent: bool,\n    pub mine: bool,\n    pub state: Option<ThreadState>,\n}"
    ],
    [
     "ToastAction",
     128,
     "/// What a toast's one button does.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub enum ToastAction {\n    Thread(String),\n    Orphaned,\n    /// Lets the local command answer questions (asked once).\n    AllowAsk,\n    /// Undo: puts a deleted thread back at its index; the ISO time it was deleted.\n    Restore(Box<Thread>, usize, String),\n}"
    ],
    [
     "AgentToast",
     138,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct AgentToast {\n    pub key: String,\n    pub title: String,\n    pub action: Option<ToastAction>,\n    /// When it showed, or when the pointer last left it.\n    pub since: Instant,\n    pub hovered: bool,\n}"
    ],
    [
     "Seen",
     164,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\nstruct Seen {\n    messages: usize,\n    orphaned: bool,\n}"
    ],
    [
     "ConversationState",
     170,
     "#[derive(Default)]\npub struct ConversationState {\n    pub filter: ConvFilter,\n    /// Settled starts folded; the other sections and the rounds start open.\n    pub settled_open: bool,\n    pub folded: BTreeSet<Section>,\n    pub rounds_folded: bool,\n    /// The orphan whose `Close…` reasons are showing.\n    pub closing: Option<String>,\n    /// Threads whose latest comment shows whole rather than as one line.\n    pub expanded: BTreeSet<String>,\n    pub presence: Presence,\n    pub toasts: Vec<AgentToast>,\n    /// Per thread, what the last poll saw; `None` until the first load.\n    seen: Option<BTreeMap<String, Seen>>,\n    seen_version: u64,\n    /// The key list the last poll saw; a new allocation means a load installed.\n    load_mark: usize,\n    /// `i` passed the last waiting item; the next `i` starts over.\n    w_wrapped: bool,\n    /// The cursor a remote highlight left; moving it clears the spotlight.\n    spot_cursor: Option<(usize, LineRef)>,\n}"
    ]
   ],
   "app/diagram.rs": [
    [
     "DiagramPage",
     18,
     "pub struct DiagramPage {\n    pub target: usize,\n    /// Default graph for the Overview, independent of the active Map tab.\n    pub primary: usize,\n    pub zoom: Zoom,\n    pub hover: Option<ItemId>,\n    /// The node the side pane shows and `c`/`?` comment on: set only by pressing a node.\n    pub selected: Option<String>,\n    /// The diagram body's width when last laid out; a change re-fits.\n    pub seen_width: f32,\n    /// The overview's animated diagrams, read when it loads; each lays itself out the first\n    /// time its tab shows.\n    pub lab: Option<Lab>,\n    /// The registry indices of the styles the overview carries, in tab order.\n    pub lab_styles: Vec<usize>,\n    /// What `lab` was read from, so a reload with the same diagrams keeps it.\n    lab_source: Option<OverviewDiagrams>,\n    /// An animated diagram's tab is showing rather than a view of the graph.\n    pub lab_on: bool,\n    /// Its canvas as last laid out.\n    pub lab_size: [f32; 2],\n}"
    ],
    [
     "MapTab",
     61,
     "/// One Map tab: an animated diagram (a registry index) or a view of the graph (a target).\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum MapTab {\n    Lab(usize),\n    View(usize),\n}"
    ]
   ],
   "app/editor.rs": [],
   "app/edits.rs": [
    [
     "Pace",
     18,
     "/// When one repo is next checked.\n#[derive(Clone, Copy, Debug)]\npub(crate) struct Pace {\n    wait: Duration,\n    due: Option<Instant>,\n    refocus: u64,\n}"
    ],
    [
     "Poller",
     57,
     "/// One repo's checks; its thread and the tests both step it with [`Poller::tick`].\npub(crate) struct Poller {\n    pub(crate) dir: PathBuf,\n    pace: Pace,\n}"
    ],
    [
     "GateState",
     81,
     "#[derive(Default)]\nstruct GateState {\n    blurred: bool,\n    refocus: u64,\n    stop: bool,\n}"
    ],
    [
     "Gate",
     89,
     "/// The window's focus as the pollers see it; dropping it ends their threads.\n#[derive(Default)]\npub(crate) struct Gate(Arc<(Mutex<GateState>, Condvar)>);"
    ]
   ],
   "app/filter.rs": [
    [
     "FilterState",
     11,
     "#[derive(Default)]\npub struct FilterState {\n    /// The filtered files' diff while a filter is active.\n    pub subset: Option<Subset>,\n}"
    ]
   ],
   "app/find.rs": [
    [
     "Find",
     18,
     "#[derive(Default)]\npub struct Find {\n    pub open: bool,\n    pub edit: TextEdit,\n    pub query: String,\n    /// `(file in the active diff, line index)` per match.\n    pub hits: Vec<(usize, u32)>,\n    pub at: usize,\n    /// The files `hits` index: the active diff's file pointers when they were found.\n    scope: Vec<usize>,\n    fuzzy: bool,\n}"
    ]
   ],
   "app/folds.rs": [],
   "app/layout.rs": [
    [
     "MoreSub",
     26,
     "/// A submenu of the top bar's `⋯` menu.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum MoreSub {\n    /// Theme and Density.\n    Appearance,\n}"
    ],
    [
     "Menus",
     33,
     "/// Which of the shell's menus and popovers is open; one at a time.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct Menus {\n    /// The top bar's `⋯`, and which of its submenus.\n    pub more: bool,\n    pub more_sub: Option<MoreSub>,\n    /// The filter chips popover under the list's filter box.\n    pub chips: bool,\n    /// A file header's `⋯`, by full-list file.\n    pub file: Option<usize>,\n    /// The status bar's diff layout menu.\n    pub layout: bool,\n    pub conv_state: bool,\n}"
    ],
    [
     "Overlay",
     56,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Overlay {\n    Files,\n    Conversation,\n    Map,\n    Tour,\n    Picker,\n    Composer,\n    Finish,\n}"
    ],
    [
     "LayoutSnapshot",
     82,
     "/// What zoom hides and `Shift+Esc` puts back.\n#[derive(Clone, Debug, PartialEq)]\npub struct LayoutSnapshot {\n    pub list_open: bool,\n    pub list_width: f32,\n    pub overlays: Vec<Overlay>,\n}"
    ],
    [
     "LayoutState",
     89,
     "#[derive(Clone, Debug, Default, PartialEq)]\npub struct LayoutState {\n    /// Open overlays, bottom first; the last is on top.\n    pub overlays: Vec<Overlay>,\n    /// The layout before zoom; `Some` while zoomed.\n    pub zoomed: Option<LayoutSnapshot>,\n}"
    ]
   ],
   "app/mod.rs": [
    [
     "Phase",
     87,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Phase {\n    Loading(String),\n    Error(String),\n    Ready,\n}"
    ],
    [
     "ComposerState",
     95,
     "/// An open comment box: on which file and lines, and whether it edits a message.\n#[derive(Clone, Debug, PartialEq)]\npub struct ComposerState {\n    /// Index into the full file list.\n    pub file: usize,\n    pub anchor: Anchor,\n    pub preview: String,\n    /// `(thread, message)` when editing an existing message.\n    pub edit_of: Option<(String, String)>,\n}"
    ],
    [
     "PaletteState",
     105,
     "#[derive(Default)]\npub struct PaletteState {\n    pub open: bool,\n    pub edit: TextEdit,\n    pub sel: usize,\n    pub cache: std::cell::RefCell<crate::palette::Cache>,\n}"
    ],
    [
     "Timings",
     113,
     "#[derive(Clone, Copy, Debug, Default)]\npub struct Timings {\n    pub launch: Option<Instant>,\n    /// Launch → loader done, data → first frame drawn with it, launch → that frame.\n    pub load_ms: f64,\n    pub data_to_frame_ms: f64,\n    pub launch_to_frame_ms: f64,\n    pub installed: Option<Instant>,\n}"
    ],
    [
     "App",
     122,
     "pub struct App {\n    pub(crate) design: crate::design::Design,\n    pub launch: Launch,\n    pub shared: Arc<Shared>,\n    pub session_path: Option<PathBuf>,\n    pub settings_path: Option<PathBuf>,\n    pub settings: Settings,\n    /// The settings as this window last loaded or saved them: what a save diffs against.\n    settings_saved: Settings,\n    pub autosave: Option<Autosave>,\n    pub phase: Phase,\n    pub repos: Vec<RepoInfo>,\n    pub resolved: Vec<Option<Resolved>>,\n    pub diff: DiffState,\n    /// Blocks that moved within the diff, by full-list file index.\n    pub moves: Arc<rain_core::moves::Moves>,\n    pub keys: Vec<String>,\n    pub hashes: Vec<String>,\n    by_key: BTreeMap<String, usize>,\n    pub tree: TreeState,\n    pub overview: Option<Loaded>,\n    pub overview_issues: Vec<String>,\n    pub tags: BTreeMap<String, FileTag>,\n    /// The overview's `why` per file key.\n    pub why: BTreeMap<String, String>,\n    /// Threads not on a hunk line, by file: their code changed, or their lines are outside the\n    /// diff. The strip shows them less those whose opened context shows ([`App::strip_threads`]).\n    pub unplaced: BTreeMap<usize, Vec<String>>,\n    pub chapters: Chapters,\n    /// The session as last seen, and its version.\n    pub mirror: Session,\n    /// Per file, whether the mirror has it viewed at its current hash (see [`App::is_viewed`]).\n    viewed_files: Vec<bool>,\n    pub seen_version: u64,\n    pub seen_overview_version: u64,\n    pub chapter: usize,\n    pub filter: FilterState,\n    /// The session version the filter subset was last checked against.\n    filter_version: u64,\n    pub composer: Option<ComposerState>,\n    pub composer_edit: TextEdit,\n    pub reply_to: Option<String>,\n    pub reply_edit: TextEdit,\n    /// Unsent reply text per thread, back when that thread's reply opens again; not saved.\n    pub reply_drafts: BTreeMap<String, String>,\n    pub expanded: BTreeSet<String>,\n    /// Threads and notes (`note:<id>`) folded into the gutter; kept across reloads, not saved.\n    pub folded: BTreeSet<String>,\n    /// The note open in the Intent window.\n    pub popped_note: Option<String>,\n    /// Active time toward the break reminder, and its rain.\n    pub rest: rest::Rest,\n    pub focused_thread: Option<String>,\n    pub palette: PaletteState,\n    pub find: Find,\n    pub diagram: DiagramPage,\n    diagram_layouts: Vec<std::cell::OnceCell<Option<Layout>>>,\n    /// The list pane; closed it draws as a rail.\n    pub sidebar: PaneState,\n    pub layout: LayoutState,\n    pub menus: Menus,\n    pub board: BoardState,\n    pub picker: PickerState,\n    pub conversation: ConversationState,\n    pub brief: BriefState,\n    pub tour: TourState,\n    pub ask: AskState,\n    pub review: ReviewState,\n    pub composer_ui: ComposerUi,\n    pub reloader: ReloadState,\n    pub ruler: RulerState,\n    pub verify_card: VerifyCard,\n    pub shortcuts: ShortcutsState,\n    pub playground: PlaygroundState,\n    /// Bumped whenever the active keymap is replaced, so cached hints rebuild.\n    pub keymap_gen: u64,\n    pub(crate) key_wait: crate::keys::KeyWait,\n    pub diff_width: f32,\n    pub window_width: f32,\n    pub window_height: f32,\n    /// A window size laid out since the last save.\n    window_size: Option<(f32, f32)>,\n    pub status: String,\n    pub warm: bool,\n    /// The code palette the highlighter was made for, and the scheme the view last drew.\n    hl_palette: Option<rain_syntax::Palette>,\n    pub seen_scheme: Cell<Scheme>,\n    pub file_icons: rain_tree::FileIcons,\n    pub avatars: avatars::Avatars,\n    pending_goto: Option<String>,\n    rx: Option<Receiver<Msg>>,\n    loader_tx: Option<Sender<Msg>>,\n    whole: wholefile::WholeFiles,\n    wake: Option<Arc<dyn Fn() + Send + Sync>>,\n    pub timings: Timings,\n    pub launcher: Launcher,\n}"
    ]
   ],
   "app/nav.rs": [],
   "app/notes.rs": [],
   "app/overview.rs": [
    [
     "ReaderTab",
     15,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub enum ReaderTab {\n    Overview,\n    #[default]\n    Changes,\n}"
    ],
    [
     "PeekTarget",
     34,
     "/// What a peek shows and where it hangs.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct PeekTarget {\n    pub key: String,\n    pub lines: Option<(u32, u32)>,\n    pub side: Side,\n    /// The element the card hangs under.\n    pub anchor: String,\n    /// The disambiguated chip label.\n    pub label: String,\n}"
    ],
    [
     "PeekRow",
     46,
     "/// One row of a peek: owned, so it can travel to the pop-out window.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct PeekRow {\n    pub old: u32,\n    pub new: u32,\n    pub kind: LineKind,\n    pub text: String,\n    /// Byte ranges of `text` that changed against its paired line.\n    pub words: Vec<Range<usize>>,\n    /// Inside the cited lines.\n    pub cited: bool,\n    /// Lines the diff does not show sit between this row and the one before.\n    pub gap_before: bool,\n}"
    ],
    [
     "PeekContent",
     61,
     "/// A peek's lines and title, independent of any window.\n#[derive(Clone, Debug, Default, PartialEq, Eq)]\npub struct PeekContent {\n    pub title: String,\n    pub key: String,\n    pub lang: Option<String>,\n    pub rows: Vec<PeekRow>,\n}"
    ],
    [
     "PeekState",
     69,
     "#[derive(Default)]\npub struct PeekState {\n    pub open: Option<PeekTarget>,\n    /// Opened by a press: leaving it does not close it.\n    pub pinned: bool,\n    hover: Option<(PeekTarget, Instant)>,\n    leave: Option<Instant>,\n    /// The Overview page's viewport top and content top, and how far it was scrolled when the\n    /// peek opened.\n    page_top: Option<f32>,\n    body_top: Option<f32>,\n    scroll_at_open: Option<f32>,\n}"
    ]
   ],
   "app/picker.rs": [
    [
     "PickerState",
     26,
     "#[derive(Default)]\npub struct PickerState {\n    pub edit: TextEdit,\n    pub sel: usize,\n    /// The panel's size when a resize drag began.\n    pub drag_from: Option<(f32, f32)>,\n    /// Normal mode's first `g` of `gg`.\n    pub pending_g: bool,\n    pub cache: std::cell::RefCell<Cache>,\n}"
    ],
    [
     "Target",
     37,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Target {\n    File(usize),\n    Group(Group),\n    Brief(String),\n    Node(String),\n    Step(String),\n    Thread(String),\n}"
    ],
    [
     "Entry",
     47,
     "#[derive(Clone, Debug, PartialEq)]\npub struct Entry {\n    /// `File`, `Group`, `Brief`, `Map`, `Tour`, `Waiting`.\n    pub kind: &'static str,\n    pub label: String,\n    /// The folder, a count or the section's first words.\n    pub detail: String,\n    pub target: Target,\n}"
    ],
    [
     "Cache",
     70,
     "/// The entries with the text each is matched on, kept while what they show stands; and the\n/// last query's rows, so a redraw or a move of the selection matches nothing again.\n#[derive(Default)]\npub struct Cache {\n    source: Option<Source>,\n    entries: Vec<Entry>,\n    /// The rows of an empty query, and whether the first is the file the last jump left.\n    blank: (Vec<u32>, bool),\n    /// `detail/label` per entry, and where the label starts: made at the first query, so\n    /// opening the picker costs no more than listing its entries.\n    hay: Vec<(String, usize)>,\n    /// Per entry, what orders equal scores: made at the first query, as `hay` is.\n    ties: Vec<Tie>,\n    query: Option<String>,\n    /// The entries holding all the query's letters: all that a query typed on from it can\n    /// match. `None` is every entry.\n    held: Option<Vec<u32>>,\n    rows: Vec<u32>,\n    /// Per row, the byte ranges of its label the query matched.\n    marks: Vec<Vec<Range<usize>>>,\n    /// Per file row, the byte ranges of its folder the query matched.\n    folder_marks: Vec<Vec<Range<usize>>>,\n    matcher: Matcher,\n    /// Passes over the entries so far.\n    pub scans: u32,\n    /// Rows whose matched letters were looked up so far.\n    pub marked: u32,\n}"
    ]
   ],
   "app/place.rs": [
    [
     "Captured",
     16,
     "/// A place plus what finds it again in a changed diff.\n#[derive(Clone, Debug, PartialEq)]\npub struct Captured {\n    pub place: ReadingPlace,\n    /// The text of the line the place is on, as it read.\n    pub text: Option<String>,\n    /// How far below the viewport's top that line sat, in points.\n    pub dy: Option<f32>,\n}"
    ]
   ],
   "app/playground.rs": [
    [
     "PlaygroundState",
     14,
     "#[derive(Default)]\npub struct PlaygroundState {\n    pub open: bool,\n    pub lab: Lab,\n    pub size: [f32; 2],\n}"
    ]
   ],
   "app/reload.rs": [
    [
     "Stale",
     25,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Stale {\n    Commits {\n        repo: String,\n        branch: String,\n        commits: Option<u32>,\n        sha: String,\n    },\n    /// Files of a working-tree or index diff; `repo` is named when the window has several.\n    Edits { repo: Option<String> },\n}"
    ],
    [
     "Watched",
     55,
     "/// One watched repo: what the watch compares the target with.\n#[derive(Clone, Debug)]\nstruct Watched {\n    id: String,\n    dir: PathBuf,\n    target: String,\n    loaded: String,\n    head: String,\n    edits: Option<EditSpec>,\n}"
    ],
    [
     "EditSpec",
     66,
     "/// A working-tree or index diff as loaded, for noticing edits under it.\n#[derive(Clone, Debug)]\nstruct EditSpec {\n    resolved: Resolved,\n    untracked: bool,\n    mark: u64,\n}"
    ],
    [
     "ReloadCounts",
     74,
     "/// What a reload changed, for its message.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub struct ReloadCounts {\n    pub moved: usize,\n    pub addressed: usize,\n    pub orphaned: usize,\n    pub changed_files: usize,\n}"
    ],
    [
     "ReloadState",
     108,
     "#[derive(Default)]\npub struct ReloadState {\n    pub(super) loading: bool,\n    pub(super) requested: bool,\n    watches: Arc<Mutex<Vec<GitWatch>>>,\n    watch_started: bool,\n    check: Check,\n    /// Each repo's edit mark from the load being installed, in repo order.\n    pub(crate) edit_marks: Vec<Option<u64>>,\n    gate: Gate,\n    pub banner: Option<Stale>,\n    pub toast: Option<(String, Instant)>,\n    pub counts: Option<ReloadCounts>,\n    pub(crate) pending_place: Option<Captured>,\n    pub(crate) saved_place: Option<(String, Option<u32>, Side, i64)>,\n    /// The file, line and side the place last scheduled a save for.\n    pub(crate) touched_place: Option<(String, Option<u32>, Side)>,\n    /// The place moved by a scroll alone since then, unsaved.\n    pub(crate) place_unsaved: bool,\n    installs: u32,\n    /// Each thread's anchor state and `addressed?` as of the last install.\n    anchors: BTreeMap<String, (AnchorState, bool)>,\n    /// Per file, the hunks whose text changed since the file was viewed.\n    pub changed: BTreeMap<usize, Vec<usize>>,\n}"
    ],
    [
     "Check",
     404,
     "/// What a repo's watches read and write.\n#[derive(Clone, Default)]\npub(crate) struct Check(Arc<Mutex<Reports>>);"
    ],
    [
     "Reports",
     407,
     "#[derive(Default)]\nstruct Reports {\n    targets: Arc<[Watched]>,\n    checked: HashMap<PathBuf, Option<Stale>>,\n    edited: HashSet<PathBuf>,\n    found: Option<Option<Stale>>,\n}"
    ]
   ],
   "app/remote.rs": [],
   "app/rest.rs": [
    [
     "Weather",
     31,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum Weather {\n    Clear,\n    /// Raining since then.\n    Flood(Instant),\n    /// Draining since then, from the level it had reached.\n    Drain(Instant, u16),\n}"
    ],
    [
     "Rest",
     40,
     "#[derive(Clone, Debug)]\npub struct Rest {\n    pub active: Duration,\n    /// The frame clock in seconds, which every weather animation is drawn from.\n    pub clock: f32,\n    /// The clock the weather was last moved at.\n    pub drawn: f32,\n    /// The weather's bound values, moved each frame without a rebuild.\n    pub(crate) motion: crate::view::WeatherMotion,\n    /// The count to put back when a preview's rain ends.\n    pub preview: Option<Duration>,\n    pub checked: Option<Instant>,\n    pub weather: Weather,\n    /// The OS asks for reduced motion, as the last view saw it: the weather holds still.\n    pub calm: Cell<bool>,\n}"
    ]
   ],
   "app/retention.rs": [
    [
     "Cache",
     28,
     "pub(super) struct Cache {\n    files: usize,\n    bytes: u64,\n    max_entry: u64,\n    age: Duration,\n    owns: fn(&str) -> bool,\n    writes: Mutex<usize>,\n}"
    ]
   ],
   "app/review.rs": [
    [
     "Lens",
     16,
     "/// The lens on screen: the round it compares with and the subset it built.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Lens {\n    pub round: u32,\n    pub files: Vec<usize>,\n    pub hunks: usize,\n}"
    ],
    [
     "ReviewState",
     23,
     "#[derive(Default)]\npub struct ReviewState {\n    pub verdict: Option<Verdict>,\n    pub summary: TextEdit,\n    /// Each repo's loaded target when the dialog opened.\n    opened: Vec<(String, String)>,\n    generation: u32,\n    /// Why the last Submit was refused.\n    pub refused: Option<String>,\n    pub lens: Option<Lens>,\n    /// The round whose lens git is still working out.\n    lens_pending: Option<u32>,\n}"
    ],
    [
     "LensJob",
     40,
     "/// One repo's `line_maps` call, owned so it can run on another thread.\npub(crate) struct LensJob {\n    repo: usize,\n    dir: std::path::PathBuf,\n    resolved: rain_git::Resolved,\n    from: String,\n    paths: Vec<String>,\n}"
    ],
    [
     "Warning",
     60,
     "/// One line of the dialog's checklist.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Warning {\n    pub text: String,\n    /// Offers \"Go to first\": the first Must file not viewed.\n    pub go_to_must: bool,\n}"
    ]
   ],
   "app/ruler.rs": [
    [
     "RulerState",
     18,
     "/// Fed by the diff viewport's scroll handler, read by the ruler's thumb without a view run.\npub struct RulerState {\n    /// The viewport's vertical `[offset, max, viewport, drawn]` from its last `ScrollPos`.\n    pub live: Live<[f32; 4]>,\n    /// The thumb's rect on the track, `[x, y, w, h]`.\n    pub thumb: Live<[f32; 4]>,\n    /// The track's height, from its layout; shared with the scroll handler.\n    pub track: Rc<Cell<f32>>,\n    /// The pointer is over the track or holds it.\n    pub hot: Live<f32>,\n    /// The full-list file the pointer last pointed at on the track.\n    pub pointing: Option<usize>,\n}"
    ]
   ],
   "app/session.rs": [],
   "app/shortcuts.rs": [
    [
     "Conflict",
     15,
     "/// A recorded key that another command already has.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub struct Conflict {\n    pub cmd: Command,\n    pub chord: Chord,\n    pub holder: Command,\n}"
    ],
    [
     "ShortcutsState",
     21,
     "pub struct ShortcutsState {\n    pub open: bool,\n    pub profile: Profile,\n    /// Command id to its keys, as the settings file keeps them.\n    pub overrides: BTreeMap<String, Vec<String>>,\n    /// The keymap the draft makes, rebuilt on each change.\n    pub draft: Keymap,\n    /// The profile's own keymap, rebuilt only when the profile changes.\n    defaults: Keymap,\n    /// Counts the draft's rebuilds, so rows and matches redo only after a change.\n    pub generation: u64,\n    /// The last search: its query, the draft's generation and what matched.\n    found: RefCell<Option<(String, u64, Vec<Command>)>>,\n    pub search: TextEdit,\n    /// The command the next key press is recorded for.\n    pub recording: Option<Command>,\n    pub conflict: Option<Conflict>,\n    /// The screen's own message line: a refused key, a conflict, what was saved.\n    pub note: String,\n}"
    ]
   ],
   "app/tour/save.rs": [
    [
     "Snapshot",
     10,
     "struct Snapshot {\n    path: PathBuf,\n    saved: Saved,\n}"
    ],
    [
     "Mailbox",
     23,
     "#[derive(Default)]\nstruct Mailbox {\n    latest: Option<Snapshot>,\n    notice: Option<String>,\n    failed: bool,\n}"
    ],
    [
     "TourSaves",
     44,
     "#[derive(Default)]\npub(super) struct TourSaves {\n    state: Arc<Mutex<Mailbox>>,\n    tx: Option<SyncSender<()>>,\n    worker: Option<JoinHandle<()>>,\n}"
    ]
   ],
   "app/tour.rs": [
    [
     "TourStage",
     24,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub enum TourStage {\n    #[default]\n    Start,\n    Step,\n    End,\n}"
    ],
    [
     "Anchored",
     34,
     "/// Where a step's range sits in the loaded diff, and the text it held when the tour first saw it.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\")]\npub struct Anchored {\n    pub key: String,\n    pub side: Side,\n    pub lines: (u32, u32),\n    /// The cite's own lines when this was anchored; a new brief that moves them re-anchors.\n    pub cite_lines: Option<(u32, u32)>,\n    pub text: Vec<String>,\n    /// The code under the step changed since the tour first saw it.\n    #[serde(default)]\n    pub changed: bool,\n}"
    ],
    [
     "TourView",
     48,
     "/// A step as the card shows it.\n#[derive(Clone, Debug, PartialEq)]\npub struct TourView {\n    pub id: String,\n    pub title: String,\n    pub text: String,\n    pub cite: Cite,\n    /// `None` when the cite names no file of this diff.\n    pub at: Option<Anchored>,\n    /// Set for a step the agent drives through `POST /api/highlight`.\n    pub live: bool,\n}"
    ],
    [
     "Finding",
     61,
     "/// A thread on the step's range, and who found it.\n#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Finding {\n    pub id: String,\n    pub who: FoundBy,\n    pub body: String,\n}"
    ],
    [
     "FoundBy",
     68,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub enum FoundBy {\n    You,\n    Agent,\n    Both,\n}"
    ],
    [
     "Saved",
     87,
     "/// What a session keeps of its tour.\n#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\nstruct Saved {\n    stage: TourStage,\n    step: usize,\n    my_pass_first: bool,\n    understood: Vec<usize>,\n    revealed: Vec<usize>,\n    anchors: Vec<Option<Anchored>>,\n}"
    ],
    [
     "Scroll",
     98,
     "/// Whether putting a step up scrolls the reader to it.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\nenum Scroll {\n    Never,\n    IfHidden,\n    Always,\n}"
    ],
    [
     "TourState",
     114,
     "pub struct TourState {\n    pub stage: TourStage,\n    /// The step on screen, 0-based.\n    pub step: usize,\n    pub my_pass_first: bool,\n    pub understood: BTreeSet<usize>,\n    /// Steps whose findings were revealed under \"My pass first\".\n    pub revealed: BTreeSet<usize>,\n    /// One per step, in step order.\n    pub anchors: Vec<Option<Anchored>>,\n    /// Left with `Esc` mid-tour: `Enter` or `T` resumes.\n    pub resumable: bool,\n    /// The step an agent's highlight put up when the brief has no such step.\n    pub live: Option<TourView>,\n    /// Thread ids the reader leaves out while their step's findings are hidden.\n    pub hidden: BTreeSet<String>,\n    /// The spotlight should be put up (and the range scrolled to) at the next poll.\n    pending: Option<Scroll>,\n    /// The spot this tour last put up, to put it back after a rebuild and take it down on leave.\n    spot: Option<(usize, Spot)>,\n    /// The key list the anchors were checked against; a new allocation means a load installed.\n    load_mark: usize,\n    loaded: Option<PathBuf>,\n    saves: TourSaves,\n}"
    ]
   ],
   "app/verify.rs": [
    [
     "VerifyCard",
     20,
     "/// The floating card's geometry and its fields. Its position is a live value: a drag moves it\n/// with no view run.\npub struct VerifyCard {\n    /// The card's top-left in window points, as drawn.\n    pub pos: Live<[f32; 2]>,\n    size: Cell<[f32; 2]>,\n    window: Cell<[f32; 2]>,\n    reader: Cell<[f32; 4]>,\n    /// Where a drag on the head started, and where it has got to.\n    drag: Option<([f32; 2], [f32; 2])>,\n    /// The press that ends a drag doesn't fold the card; it comes with the release, so the mark\n    /// lapses quickly and a drag released off the head can't swallow a later click or Enter.\n    swallow_press: Option<std::time::Instant>,\n    pub editing: Option<ItemRef>,\n    pub edit: TextEdit,\n    pub add: TextEdit,\n}"
    ]
   ],
   "app/vim.rs": [],
   "app/wholefile/reader.rs": [
    [
     "Budget",
     16,
     "pub(super) struct Budget {\n    pub limit: usize,\n    pub used: AtomicUsize,\n}"
    ],
    [
     "Reservation",
     31,
     "pub(super) struct Reservation {\n    budget: Arc<Budget>,\n    pub bytes: usize,\n}"
    ],
    [
     "Input",
     65,
     "struct Input<'a> {\n    raw: Vec<u8>,\n    charge: &'a mut Reservation,\n    cancelled: &'a AtomicBool,\n}"
    ],
    [
     "Job",
     137,
     "pub(super) struct Job {\n    pub file: usize,\n    pub cancel: Arc<AtomicBool>,\n    pub dir: PathBuf,\n    pub resolved: Resolved,\n    pub diff: Arc<FileDiff>,\n    pub budget: Arc<Budget>,\n}"
    ],
    [
     "Texts",
     146,
     "pub(super) struct Texts {\n    pub prepared: PreparedTexts,\n    pub charge: Reservation,\n}"
    ],
    [
     "Completion",
     151,
     "pub(super) struct Completion {\n    pub file: usize,\n    pub cancel: Arc<AtomicBool>,\n    pub result: Result<Texts, GitError>,\n}"
    ],
    [
     "Readers",
     199,
     "pub(super) struct Readers {\n    pub jobs: SyncSender<Job>,\n    pub results: Receiver<Completion>,\n}"
    ]
   ],
   "app/wholefile.rs": [
    [
     "Series",
     30,
     "struct Series {\n    total: usize,\n    pending: BTreeSet<usize>,\n    skipped: String,\n    failed: usize,\n    limited: usize,\n}"
    ],
    [
     "WholeFiles",
     39,
     "#[derive(Default)]\npub(crate) struct WholeFiles {\n    budget: Arc<Budget>,\n    installed: HashMap<usize, Reservation>,\n    waiting: VecDeque<usize>,\n    tickets: HashMap<usize, Arc<AtomicBool>>,\n    readers: Option<Readers>,\n    incoming: usize,\n    ready: VecDeque<Completion>,\n    series: Option<Series>,\n}"
    ]
   ],
   "design/geometry.rs": [
    [
     "Identity",
     66,
     "#[derive(Clone, Debug, PartialEq)]\npub(super) struct Identity {\n    pub(super) path: String,\n    role: &'static str,\n    label: Option<String>,\n    text: Option<String>,\n}"
    ]
   ],
   "design/input.rs": [],
   "design/marks.rs": [
    [
     "Tool",
     7,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub(super) enum Tool {\n    #[default]\n    Inspect,\n    Horizontal,\n    Vertical,\n    Rectangle,\n}"
    ],
    [
     "Marks",
     27,
     "/// Manual marks use window coordinates in logical points. A drag edits a draft until release.\n#[derive(Clone, Debug, Default)]\npub(super) struct Marks {\n    pub(super) tool: Tool,\n    pub(super) snap: bool,\n    placed: Vec<Mark>,\n    selected: Option<usize>,\n    drag: Option<Gesture>,\n}"
    ],
    [
     "Mark",
     36,
     "#[derive(Clone, Copy, Debug, PartialEq)]\npub(super) enum Mark {\n    /// The coordinate along the axis perpendicular to the line.\n    Guide { axis: usize, at: f32 },\n    /// Left, top, width and height.\n    Rectangle(Rect),\n}"
    ],
    [
     "Gesture",
     44,
     "#[derive(Clone, Copy, Debug)]\nstruct Gesture {\n    start: Point,\n    edit: Edit,\n    draft: Mark,\n}"
    ],
    [
     "Edit",
     51,
     "#[derive(Clone, Copy, Debug)]\nenum Edit {\n    PlaceGuide { axis: usize },\n    Guide { axis: usize, at: f32 },\n    Create { anchor: Point },\n    Move { rect: Rect },\n    Resize { rect: Rect, edges: [Option<usize>; 2] },\n}"
    ]
   ],
   "design/mod.rs": [
    [
     "Design",
     29,
     "#[derive(Clone, Debug)]\npub(crate) struct Design {\n    pub(crate) enabled: bool,\n    pub(crate) paused: bool,\n    guides: bool,\n    centers: bool,\n    parents: bool,\n    measure: bool,\n    details: bool,\n    pub(crate) grid: u8,\n    pub(crate) alt: bool,\n    pub(crate) point: Option<[f32; 2]>,\n    marks: Marks,\n    pin: Option<Identity>,\n    history: Vec<Identity>,\n    frame: RefCell<Snapshot>,\n}"
    ],
    [
     "Snapshot",
     68,
     "#[derive(Default, Clone, Debug)]\nstruct Snapshot {\n    size: [f32; 2],\n    nodes: Vec<ElementInfo>,\n    spare: Vec<ElementInfo>,\n    motion: Vec<MotionElement>,\n    previous: Vec<MotionElement>,\n    quiet: Option<(u64, u64)>,\n    hover: Option<usize>,\n    point: Option<[f32; 2]>,\n    ids: Vec<rune::NodeId>,\n    at: Vec<u32>,\n    scale: f32,\n    backdrop: Option<rune::Color>,\n    backed: (bool, Option<rune::NodeId>),\n}"
    ]
   ],
   "design/overlay/manual.rs": [],
   "design/overlay/panel.rs": [],
   "design/overlay.rs": [
    [
     "Context",
     39,
     "#[derive(Clone, Copy)]\npub(super) struct Context {\n    pub(super) backdrop: Option<Color>,\n    pub(super) scale: f32,\n}"
    ],
    [
     "Drawing",
     142,
     "struct Drawing {\n    size: [f32; 2],\n    px: f32,\n    lines: Shape,\n    reserved: Vec<Rect>,\n    labels: Vec<El>,\n}"
    ]
   ],
   "design_off.rs": [
    [
     "Design",
     23,
     "#[derive(Clone, Debug, Default)]\npub(crate) struct Design {\n    pub(crate) enabled: bool,\n    pub(crate) paused: bool,\n    #[allow(dead_code)]\n    pub(crate) alt: bool,\n}"
    ]
   ],
   "icon.rs": [],
   "keys.rs": [
    [
     "HeldKey",
     16,
     "/// The first key of a two-key shortcut, with when it acts alone if it does.\npub(crate) struct HeldKey {\n    ev: KeyEvent,\n    chord: Chord,\n    due: Option<Instant>,\n}"
    ],
    [
     "KeyWait",
     23,
     "#[derive(Default)]\npub(crate) struct KeyWait {\n    pub(crate) held: Option<HeldKey>,\n    /// While a held key runs alone and the next is read after it: the event changed what the\n    /// view reads, so a key that only waits doesn't ask for no view.\n    pub(crate) loud: bool,\n}"
    ]
   ],
   "lib.rs": [
    [
     "PendingLoad",
     156,
     "/// A normal CLI launch has already restored its session by the time we enter Rune.\n/// Start Git while the OS creates the window. Tooling and scenes keep their own load paths.\nstruct PendingLoad {\n    tx: std::sync::mpsc::Sender<load::Msg>,\n    rx: std::sync::mpsc::Receiver<load::Msg>,\n    wake: Arc<OnceLock<rune::Waker>>,\n}"
    ]
   ],
   "load.rs": [
    [
     "Publication",
     18,
     "pub(crate) struct Publication {\n    pub(crate) repos: Vec<rain_core::SessionRepo>,\n    files: Vec<rain_core::RepoFiles>,\n    triage: serde_json::Value,\n    overview_version: Option<u64>,\n    anchors: Option<(u64, Vec<rain_core::Thread>, Vec<rain_core::Thread>)>,\n    notes: Option<(u64, Vec<rain_core::Note>)>,\n    imports: Vec<Vec<rain_core::CommentImport>>,\n}"
    ],
    [
     "Data",
     65,
     "pub struct Data {\n    pub(crate) publication: Publication,\n    pub repos: Vec<RepoInfo>,\n    /// In reading order.\n    pub files: Vec<FileDiff>,\n    /// `<repoId>/<path>` per file.\n    pub keys: Vec<String>,\n    pub hashes: Vec<String>,\n    pub resolved: Vec<Option<Resolved>>,\n    /// Per repo, the mark of a working-tree or index diff, taken before the diff was read.\n    pub edit_marks: Vec<Option<u64>>,\n    pub overview: Option<Loaded>,\n    /// Validation issues or load errors of the overview, for the banner.\n    pub overview_issues: Vec<String>,\n    /// Every file's tag: the overview's when there is one, else the triage group's.\n    pub tags: BTreeMap<String, FileTag>,\n    /// Groups, reasons and facts; `triage.items` is in the same order as `keys`.\n    pub triage: Triage,\n    /// Blocks that moved within the diff, by the files' order here.\n    pub moves: rain_core::moves::Moves,\n    pub timings: Timings,\n}"
    ],
    [
     "Timings",
     89,
     "#[derive(Clone, Copy, Debug, Default)]\npub struct Timings {\n    pub diff_ms: f64,\n    pub overview_ms: f64,\n    pub total_ms: f64,\n}"
    ],
    [
     "Msg",
     95,
     "pub enum Msg {\n    Progress(String),\n    Done(Box<Result<Data, String>>),\n    Warm,\n    /// Git's answer for the since-round lens, for the install it was asked under.\n    Lens {\n        round: u32,\n        installs: u32,\n        announce: bool,\n        maps: crate::app::LineMaps,\n    },\n}"
    ],
    [
     "GitRepo",
     206,
     "struct GitRepo {\n    info: RepoInfo,\n    resolved: Resolved,\n    edit_mark: Option<u64>,\n    files: Vec<FileDiff>,\n    similarity: Vec<Option<u8>>,\n    formatting_only: Vec<String>,\n}"
    ]
   ],
   "note_window.rs": [
    [
     "NoteContent",
     16,
     "/// What the window shows: the note as owned data, so it crosses from the main window.\n#[derive(Clone, Debug, Default, PartialEq)]\npub struct NoteContent {\n    pub id: String,\n    /// `Intent` or `Note`.\n    pub label: String,\n    /// `· claude · L23–24`.\n    pub meta: String,\n    pub title: Option<String>,\n    pub body: String,\n    /// `server/src/Api/VouchersController.cs:23-24`, when it sits on a file.\n    pub place: Option<String>,\n}"
    ],
    [
     "NoteWindow",
     29,
     "#[derive(Clone, Debug, Default)]\npub struct NoteWindow {\n    pub(crate) design: Design,\n    pub content: Option<NoteContent>,\n    pub scheme: Option<Scheme>,\n    pub on_top: bool,\n}"
    ],
    [
     "Handles",
     52,
     "struct Handles {\n    window: (AppHandle<NoteWindow>, WindowHandle),\n    main: AppHandle<App>,\n}"
    ]
   ],
   "palette.rs": [
    [
     "Item",
     18,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub enum Item {\n    Cmd(Command),\n    #[cfg(feature = \"design-mode\")]\n    DesignMode,\n    File(usize),\n    Chapter(usize),\n    Thread(String),\n    /// Toggles a repo (by index) in the file filter.\n    FilterRepo(u16),\n    FilterTag(FileTag),\n    Note(String),\n    Layout(ViewLayout),\n    Theme(Theme),\n    Profile(Profile),\n    Ask(AskItem),\n    /// A row of [`VIM`].\n    Vim(usize),\n}"
    ],
    [
     "Entry",
     64,
     "#[derive(Clone, Debug, PartialEq, Eq)]\npub struct Entry {\n    pub item: Item,\n    pub label: String,\n    /// Chord, tag or location shown at the row's end.\n    pub hint: String,\n    pub kind: &'static str,\n}"
    ],
    [
     "Asked",
     301,
     "/// The last query, compiled; `loose` forgives a typo, when a term is long enough for one.\nstruct Asked {\n    text: String,\n    strict: Query,\n    loose: Option<Query>,\n}"
    ],
    [
     "Marked",
     307,
     "struct Marked {\n    query: String,\n    labels: Vec<String>,\n    marks: Marks,\n}"
    ],
    [
     "Cache",
     317,
     "/// [`entries`] with their labels lowercased, kept while what they show stands; and the last\n/// query's matches, which a query typed on from it only narrows, so a redraw or a move of the\n/// selection matches nothing again.\n#[derive(Default)]\npub struct Cache {\n    source: Option<Source>,\n    entries: Vec<Entry>,\n    lower: Vec<String>,\n    asked: Option<Asked>,\n    /// The last query's matches, and the entries holding all its letters.\n    hits: Vec<(i32, usize)>,\n    held: Vec<usize>,\n    /// Its matches forgiving a typo, once nothing fitted as typed.\n    loose_hits: Option<Vec<(i32, usize)>>,\n    matcher: Matcher,\n    loose_matcher: Matcher,\n    marked: Option<Marked>,\n    /// Passes over the entries so far, and times marks were worked out.\n    pub scans: u32,\n    pub marks_made: u32,\n}"
    ]
   ],
   "peek_window.rs": [
    [
     "PeekWindow",
     13,
     "#[derive(Clone, Debug, Default)]\npub struct PeekWindow {\n    pub(crate) design: Design,\n    pub content: Option<PeekContent>,\n    /// The main window's scheme when it popped out; `None` follows the system.\n    pub scheme: Option<Scheme>,\n}"
    ]
   ],
   "render.rs": [
    [
     "Snap",
     13,
     "struct Snap {\n    title: String,\n    layout: Layout,\n    size: (f32, f32),\n}"
    ]
   ],
   "settings.rs": [
    [
     "Theme",
     13,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"kebab-case\")]\npub enum Theme {\n    #[default]\n    System,\n    Light,\n    Dark,\n    Everforest,\n    GruvboxHard,\n    GruvboxMedium,\n}"
    ],
    [
     "Density",
     67,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum Density {\n    #[default]\n    Compact,\n    Comfortable,\n}"
    ],
    [
     "ViewLayout",
     77,
     "/// How the diff lays out: split falls back to unified when a side would be too narrow (and\n/// says so), auto does the same silently, unified never splits.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum ViewLayout {\n    Auto,\n    #[default]\n    Split,\n    Unified,\n}"
    ],
    [
     "CodeSize",
     97,
     "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\npub enum CodeSize {\n    S,\n    #[default]\n    M,\n    L,\n}"
    ],
    [
     "Settings",
     106,
     "#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct Settings {\n    pub window: (f32, f32),\n    pub sidebar_width: f32,\n    #[serde(deserialize_with = \"or_default\")]\n    pub theme: Theme,\n    pub density: Density,\n    pub layout: ViewLayout,\n    pub code_size: CodeSize,\n    /// The file list beside the reader; closed it is a rail.\n    pub list_open: bool,\n    /// Bit `i` set: list section `i` is collapsed.\n    pub sidebar_sections: u16,\n    /// The `Ctrl+P` picker's panel, as last dragged.\n    #[serde(deserialize_with = \"or_default\")]\n    pub picker_size: (f32, f32),\n    /// Find in the diff matches fuzzily, not the text as typed.\n    #[serde(deserialize_with = \"or_default\")]\n    pub find_fuzzy: bool,\n    /// Editor command with `{path}` and `{line}` placeholders. Defaults to `code --goto`.\n    #[serde(skip_serializing_if = \"Option::is_none\")]\n    pub editor: Option<String>,\n    /// Who answers Question-mode threads, and how.\n    pub ask: AskSettings,\n    /// After this much active use the window rains until you take a break.\n    pub break_reminder: BreakSettings,\n    /// The shortcut profile and the user's own keys over it.\n    #[serde(deserialize_with = \"or_default\")]\n    pub keymap: KeymapSettings,\n    /// Set when the file held round-2 keys, so the caller rewrites it once without them.\n    #[serde(skip)]\n    pub migrated: bool,\n}"
    ],
    [
     "KeymapSettings",
     172,
     "/// `keymap: { profile: \"vim\" | \"vscode\" | \"jetbrains\", overrides: { \"<command id>\": [\"Ctrl+K\", \"g d\"] | [] } }`,\n/// a key being one chord or two with a space between; `timeoutMs` is optional.\n#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct KeymapSettings {\n    #[serde(deserialize_with = \"or_default\")]\n    pub profile: Profile,\n    /// As written: entries that aren't a list of key names are reported and ignored.\n    #[serde(deserialize_with = \"or_default\", skip_serializing_if = \"BTreeMap::is_empty\")]\n    pub overrides: BTreeMap<String, serde_json::Value>,\n    /// How long a key that acts alone and also starts a two-key shortcut waits for the second.\n    #[serde(deserialize_with = \"or_default\", skip_serializing_if = \"Option::is_none\")]\n    pub timeout_ms: Option<u32>,\n}"
    ],
    [
     "BreakSettings",
     228,
     "/// The break reminder: minutes of active use (input within the last few minutes), then a flood.\n#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct BreakSettings {\n    pub enabled: bool,\n    /// Active minutes before the rain; fractions work (`0.5` to try it).\n    pub minutes: f64,\n    pub snooze_minutes: f64,\n}"
    ],
    [
     "AskPrefer",
     248,
     "/// Which answerer a question goes to first.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum AskPrefer {\n    /// The agent holding `/api/events?for=agent`, with the launcher as the fallback.\n    #[default]\n    Attached,\n    Launcher,\n}"
    ],
    [
     "AskSettings",
     258,
     "/// The local command that answers a question: the prompt on stdin, the answer on stdout.\n#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]\n#[serde(rename_all = \"camelCase\", default)]\npub struct AskSettings {\n    pub enabled: bool,\n    /// `{repos}` (each repo's top folder), `{port}` and `{session}` are filled in.\n    pub command: String,\n    pub timeout_sec: u64,\n    pub max_concurrent: usize,\n    pub prefer: AskPrefer,\n    /// How long an idle attached agent gets before the launcher takes the question.\n    pub handoff_sec: u64,\n    /// Paths whose code is never put in a prompt, and that a `claude` command may not read.\n    pub redact: Vec<String>,\n    /// The user allowed the launcher once; until then a question waits for that.\n    pub allowed: bool,\n}"
    ]
   ],
   "theme.rs": [
    [
     "SyntaxLexer",
     17,
     "/// rain-syntax in a palette as the diff view's lexer.\nstruct SyntaxLexer(rain_syntax::Palette);"
    ],
    [
     "Scheme",
     45,
     "#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum Scheme {\n    Dark,\n    Light,\n    Everforest,\n    GruvboxHard,\n    GruvboxMedium,\n}"
    ],
    [
     "Surfaces",
     107,
     "#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Surfaces {\n    /// The window's ground: behind the islands, the top bar and the status line.\n    pub bar: Color,\n    /// The list island, thread cards and side islands.\n    pub panel: Color,\n    /// The reader island: the diff and the Overview.\n    pub reader: Color,\n    /// The sticky file header band.\n    pub card_head: Color,\n    /// Inset areas: inputs, the hunk bar, the group tray, Facts.\n    pub well: Color,\n    pub hairline: Color,\n    pub card_border: Color,\n    pub strong_line: Color,\n    pub selected_row: Color,\n}"
    ],
    [
     "Roles",
     127,
     "/// The colour roles beyond the surfaces and the kit's palette: raised layers, agent notes, the\n/// diff's fills, find hits and the tour's dim. Every scheme defines each one.\n#[derive(Clone, Copy, Debug, PartialEq)]\npub struct Roles {\n    /// Menus, popovers, the palette, modals and toasts.\n    pub raised: Color,\n    pub focus: Color,\n    /// The Must review marker and progress segment.\n    pub must: Color,\n    pub accent: Color,\n    pub on_accent: Color,\n    /// Agent notes: the rail and label, the card fill and its ring.\n    pub note: Color,\n    pub note_bg: Color,\n    pub note_border: Color,\n    pub add_bg: Color,\n    pub del_bg: Color,\n    pub add_word: Color,\n    pub del_word: Color,\n    /// The empty side of a split row.\n    pub filler: Color,\n    pub cursor_line: Color,\n    pub selection: Color,\n    pub find_hit: Color,\n    pub find_current: Color,\n    /// A moved block's label: its text and arrow, its pill and the pill's ring.\n    pub moved: Color,\n    pub moved_bg: Color,\n    pub moved_border: Color,\n    /// What the tour lays over the reader outside its spotlight.\n    pub spotlight_dim: Color,\n    pub shadow: Color,\n}"
    ],
    [
     "Type",
     160,
     "/// Type styles the redesign names (Segoe UI 400/600/700, JetBrains Mono 400).\n#[derive(Clone, Copy, Debug)]\npub struct Type {\n    pub title: TextStyle,\n    pub ui: TextStyle,\n    pub strong: TextStyle,\n    pub small: TextStyle,\n    pub label: TextStyle,\n    pub micro: TextStyle,\n    pub micro_mono: TextStyle,\n    pub mark: TextStyle,\n    pub h1: TextStyle,\n    pub h2: TextStyle,\n    pub body: TextStyle,\n}"
    ],
    [
     "Look",
     215,
     "#[derive(Clone, Debug)]\npub struct Look {\n    pub scheme: Scheme,\n    /// What every view and rune-kit component builds with.\n    pub kit: Kit,\n    pub s: Surfaces,\n    pub r: Roles,\n}"
    ],
    [
     "Tones",
     436,
     "/// A palette's roles: raised layers, text, and the accents for each state.\nstruct Tones {\n    raised: [&'static str; 3],\n    text: [&'static str; 3],\n    primary: &'static str,\n    on_primary: &'static str,\n    link: &'static str,\n    /// (fg, opaque tint, border) for success, warning, danger and info; no tint mixes the fg\n    /// in at an alpha, no border uses the fg.\n    states: [(&'static str, Option<&'static str>, Option<&'static str>); 4],\n}"
    ]
   ],
   "title_bar.rs": [],
   "view/board.rs": [
    [
     "RowLook",
     41,
     "/// What a list row needs of the look, shared by the virtual rows.\nstruct RowLook {\n    kit: Kit,\n    s: Surfaces,\n    r: Roles,\n    /// The rows' width as last laid out; `None` before the first layout.\n    width: Option<f32>,\n    /// What the colours and the Viewed tooltip's key come from, for a file row's memo.\n    scheme: crate::theme::Scheme,\n    viewed_key: Option<String>,\n}"
    ]
   ],
   "view/composer.rs": [],
   "view/conversation.rs": [],
   "view/diagram.rs": [],
   "view/diff.rs": [],
   "view/filter.rs": [],
   "view/find.rs": [],
   "view/finish.rs": [],
   "view/icons.rs": [],
   "view/lab.rs": [
    [
     "Slot",
     21,
     "/// Which page's lab a control drives.\n#[derive(Clone, Copy, Debug, PartialEq, Eq)]\npub(crate) enum Slot {\n    Playground,\n    Map,\n}"
    ]
   ],
   "view/messages.rs": [
    [
     "Banner",
     11,
     "pub(super) enum Banner {\n    Warning,\n    InsetWarning,\n    Success,\n}"
    ]
   ],
   "view/mod.rs": [],
   "view/notes.rs": [],
   "view/overview.rs": [],
   "view/palette.rs": [],
   "view/peek.rs": [
    [
     "Tints",
     17,
     "struct Tints {\n    line: Color,\n    gutter: Color,\n    word: Color,\n    sign: Color,\n}"
    ]
   ],
   "view/picker.rs": [],
   "view/playground.rs": [],
   "view/ruler.rs": [],
   "view/selection.rs": [
    [
     "Boxes",
     43,
     "/// Visible selection endpoints and their diff column in window points.\nstruct Boxes {\n    first: [f32; 4],\n    last: [f32; 4],\n    column: [f32; 4],\n    lines: bool,\n}"
    ]
   ],
   "view/shortcuts.rs": [],
   "view/sidebar.rs": [],
   "view/status.rs": [],
   "view/tabs.rs": [],
   "view/toolbar.rs": [
    [
     "Progress",
     59,
     "/// Viewed and total for Must review and Review; Skim and the rest are not counted.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub(crate) struct Progress {\n    pub must: (usize, usize),\n    pub review: (usize, usize),\n    pub rest: usize,\n}"
    ]
   ],
   "view/tour.rs": [
    [
     "Nav",
     239,
     "/// A nav button's label, tooltip and which side its chevron sits on.\nenum Nav {\n    Back(&'static str, &'static str),\n    Forward(&'static str, &'static str),\n}"
    ]
   ],
   "view/ui.rs": [
    [
     "Ghost",
     107,
     "/// A ghost button: icon and/or label in muted 12 point text, the hover overlay, `on` pressed.\npub(crate) struct Ghost {\n    key: String,\n    icon: Option<&'static Icon>,\n    label: Option<String>,\n    hint: Option<String>,\n    help: Option<String>,\n    on: bool,\n    height: f32,\n    extra: Vec<El>,\n}"
    ]
   ],
   "view/verify.rs": [],
   "view/weather.rs": [
    [
     "DropLive",
     23,
     "/// The values one drop's streak and splash are bound to.\n#[derive(Clone)]\nstruct DropLive {\n    streak: Live<[f32; 4]>,\n    alpha: Live<f32>,\n    splash: Live<[f32; 4]>,\n    splash_alpha: Live<f32>,\n}"
    ],
    [
     "Built",
     43,
     "/// What a flood build mounted; a frame that needs other parts rebuilds the view.\n#[derive(Clone, Copy, Debug, PartialEq)]\nstruct Built {\n    size: [f32; 2],\n    drops: bool,\n    water: bool,\n    card: bool,\n}"
    ],
    [
     "Motion",
     53,
     "/// The weather's moving parts, bound to its elements, so a frame of rain moves them in the\n/// renderer instead of rebuilding the window's view.\n#[derive(Clone)]\npub(crate) struct Motion {\n    loader_drops: RefCell<Vec<DropLive>>,\n    flood_drops: RefCell<Vec<DropLive>>,\n    bob: Live<[f32; 2]>,\n    sky: Live<Color>,\n    cloud: Live<[f32; 2]>,\n    billows: RefCell<Vec<Live<[f32; 2]>>>,\n    water: Live<[f32; 2]>,\n    card: Live<[f32; 2]>,\n    card_alpha: Live<f32>,\n    built: Cell<Option<Built>>,\n}"
    ],
    [
     "Shower",
     179,
     "/// Drops in the box from `left, top`, `w` wide, falling `fall` points to a surface; each lands\n/// with a ring that spreads and fades. `start` holds the drops back until the cloud is in.\nstruct Shower {\n    /// Prefix for the drops' keys. Their count changes every frame, and unkeyed siblings are\n    /// matched by position, so whatever came after them would re-enter (fade in) each frame.\n    key: &'static str,\n    left: f32,\n    top: f32,\n    w: f32,\n    fall: f32,\n    count: u32,\n    speed: f32,\n    width: f32,\n    alpha: f32,\n}"
    ],
    [
     "Flood",
     357,
     "/// The flood at the clock, in a window `w` by `h`.\nstruct Flood {\n    secs: f32,\n    drain: f32,\n    gather: f32,\n    fade: f32,\n    cloud_y: f32,\n    cloud_bottom: f32,\n    surface: f32,\n    water_h: f32,\n    t: f32,\n    calm: bool,\n    w: f32,\n    h: f32,\n}"
    ],
    [
     "Strike",
     631,
     "/// The lightning in the air now, if any.\nstruct Strike {\n    bright: f32,\n    core: Color,\n    glow: Color,\n    hits_card: bool,\n    from: [f32; 2],\n    main: Vec<[f32; 2]>,\n    forks: Vec<Vec<[f32; 2]>>,\n    /// How much of the bolt has drawn yet (it grows down from the cloud in a few frames).\n    grown: f32,\n}"
    ]
   ],
   "view/wholefile.rs": []
  }
 },
 "rain": {
  "root": "crates/rain",
  "deps": [
   "rain-cli"
  ],
  "modules": {
   "main.rs": []
  }
 },
 "xtask": {
  "root": "xtask",
  "deps": [
   "ico",
   "resvg"
  ],
  "modules": {
   "icon.rs": [],
   "main.rs": [
    [
     "Tier",
     90,
     "#[derive(Clone, Copy, PartialEq, Eq)]\nenum Tier {\n    S,\n    M,\n    L,\n    Xl,\n}"
    ],
    [
     "Rng",
     118,
     "struct Rng(u64);"
    ],
    [
     "Content",
     147,
     "#[derive(Clone)]\nenum Content {\n    Text {\n        lines: Vec<String>,\n        crlf: bool,\n        final_newline: bool,\n    },\n    Binary(Vec<u8>),\n}"
    ],
    [
     "PatchStats",
     879,
     "#[derive(Default)]\nstruct PatchStats {\n    files: usize,\n    hunks: usize,\n    added: usize,\n    removed: usize,\n    context: usize,\n    bytes: usize,\n}"
    ]
   ]
  }
 }
};
