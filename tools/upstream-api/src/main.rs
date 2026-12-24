//! Reads the source of whatsapp-rust and lists what an application can call and hear: the public methods of `Client`,
//! those of the feature handles it gives (`client.groups()`), and the variants of `Event`.
//!
//!   upstream-api list <source>                         one line per item
//!   upstream-api check <source> <docs>                 fails when the documents and the source do not match
//!   upstream-api update <source> <docs>                adds what is new as pending, drops what is gone and writes the pages
//!   upstream-api compare <pinned> <target> <docs>      a Markdown report; exit code 3 when something bridged changed
//!
//! The inventory is docs/upstream-api.tsv. The other pages are written from it: do not edit them.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use quote::ToTokens;
use syn::{Attribute, ImplItem, Item, ReturnType, Type, Visibility};

type Failure = Box<dyn std::error::Error>;

#[derive(Debug, Clone, PartialEq)]
struct Entry {
    signature: String,
    deprecated: bool,
}

type Api = BTreeMap<String, Entry>;

const INVENTORY: &str = "upstream-api.tsv";
const HEADER: &str = "Upstream\tStatus\t.NET";

fn main() -> ExitCode {
    let given: Vec<String> = std::env::args().skip(1).collect();
    let given: Vec<&str> = given.iter().map(String::as_str).collect();
    let done = match given[..] {
        ["list", source] => scan(Path::new(source)).map(|api| {
            for (name, entry) in api {
                println!("{name}\t{}\t{}", if entry.deprecated { "deprecated" } else { "" }, entry.signature);
            }
            0
        }),
        ["check", source, docs] => check(Path::new(source), Path::new(docs)),
        ["update", source, docs] => update(Path::new(source), Path::new(docs)),
        ["compare", pinned, target, docs] => compare(pinned, target, Path::new(docs)),
        _ => Err("use list <source>, check or update <source> <docs>, or compare <pinned> <target> <docs>".into()),
    };
    match done {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// What an item is in .NET: its status, and the methods or event types that give it.
#[derive(Debug, Clone, PartialEq)]
struct Binding {
    status: String,
    dotnet: String,
}

type Inventory = BTreeMap<String, Binding>;

fn check(source: &Path, docs: &Path) -> Result<u8, Failure> {
    let inventory = inventory(&std::fs::read_to_string(docs.join(INVENTORY))?)?;
    let mut problems = mismatches(&scan(source)?, &inventory);
    for (name, text) in pages(&inventory) {
        if std::fs::read_to_string(docs.join(name)).unwrap_or_default().replace('\r', "") != text {
            problems.push(format!("Not written from the inventory: {name}"));
        }
    }
    for problem in &problems {
        eprintln!("{problem}");
    }
    Ok(if problems.is_empty() { 0 } else { 1 })
}

fn update(source: &Path, docs: &Path) -> Result<u8, Failure> {
    let path = docs.join(INVENTORY);
    let inventory = refreshed(&scan(source)?, inventory(&std::fs::read_to_string(&path)?)?)?;
    let lines: Vec<String> =
        inventory.iter().map(|(name, x)| format!("{name}\t{}\t{}\n", x.status, x.dotnet)).collect();
    std::fs::write(path, format!("{HEADER}\n{}", lines.concat()))?;
    for (name, text) in pages(&inventory) {
        std::fs::write(docs.join(name), text)?;
    }
    Ok(0)
}

/// The inventory for another version of the library. What is bridged and gone needs a person to decide.
fn refreshed(api: &Api, mut inventory: Inventory) -> Result<Inventory, Failure> {
    let gone: Vec<&String> =
        inventory.iter().filter(|(name, x)| x.status == "complete" && !api.contains_key(*name)).map(|x| x.0).collect();
    if !gone.is_empty() {
        return Err(format!("The library no longer has what the bridge gives: {gone:?}").into());
    }
    inventory.retain(|name, _| api.contains_key(name));
    for name in api.keys() {
        let pending = || Binding { status: "pending".into(), dotnet: "-".into() };
        inventory.entry(name.clone()).or_insert_with(pending);
    }
    Ok(inventory)
}

fn compare(pinned: &str, target: &str, docs: &Path) -> Result<u8, Failure> {
    let inventory = inventory(&std::fs::read_to_string(docs.join(INVENTORY))?)?;
    let (report, breaks) = report(&scan(Path::new(pinned))?, &scan(Path::new(target))?, &inventory);
    print!("{report}");
    Ok(if breaks { 3 } else { 0 })
}

/// The status of each item: complete, pending (not made yet) or excluded (of no use outside of the library).
fn inventory(text: &str) -> Result<Inventory, Failure> {
    let mut found = Inventory::new();
    for line in text.lines().skip(1).filter(|x| !x.is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        let [name, status @ ("complete" | "pending" | "excluded"), dotnet] = fields[..] else {
            return Err(format!("The inventory has a line that is not understood: {line}").into());
        };
        if (status == "complete") == (dotnet == "-") {
            return Err(format!("Only a complete item has a .NET name: {line}").into());
        }
        if found.insert(name.into(), Binding { status: status.into(), dotnet: dotnet.into() }).is_some() {
            return Err(format!("The inventory repeats {name}.").into());
        }
    }
    Ok(found)
}

/// The pages written from the inventory: the one people read and the badge of the README.
fn pages(inventory: &Inventory) -> [(&'static str, String); 2] {
    let count = |status: &str| inventory.values().filter(|x| x.status == status).count();
    let (complete, pending, excluded) = (count("complete"), count("pending"), count("excluded"));
    let mut page = format!(
        "# What of whatsapp-rust is in .NET\n\n<!-- Written by tools/upstream-api from upstream-api.tsv. -->\n\n\
         {complete} of the {} methods and events an application can use are available, and {pending} are not made yet. \
         Another {excluded} are left out: they only make sense inside of the library.\n",
        complete + pending
    );
    let mut groups: BTreeMap<&str, Vec<(&str, &Binding)>> = BTreeMap::new();
    for (name, binding) in inventory {
        let (group, item) = name.split_once("::").unwrap_or(("", name));
        groups.entry(group).or_default().push((item, binding));
    }
    for (group, items) in groups {
        let of = |status: &str| items.iter().filter(|x| x.1.status == status).collect::<Vec<_>>();
        let names =
            |list: Vec<&(&str, &Binding)>| list.iter().map(|x| format!("`{}`", x.0)).collect::<Vec<_>>().join(", ");
        let (done, waiting, out) = (of("complete"), of("pending"), of("excluded"));
        page += &format!("\n## {group} ({}/{})\n", done.len(), done.len() + waiting.len());
        if !done.is_empty() {
            page += "\n| whatsapp-rust | .NET |\n| --- | --- |\n";
            for (item, binding) in done {
                let dotnet: Vec<String> = binding.dotnet.split("; ").map(|x| format!("`{x}`")).collect();
                page += &format!("| `{item}` | {} |\n", dotnet.join(", "));
            }
        }
        if !waiting.is_empty() {
            page += &format!("\nNot yet: {}.\n", names(waiting));
        }
        if !out.is_empty() {
            page += &format!("\nLeft out: {}.\n", names(out));
        }
    }
    let badge = format!(
        "{{\"schemaVersion\":1,\"label\":\"whatsapp-rust API\",\"message\":\"{complete}/{}\",\"color\":\"blue\"}}\n",
        complete + pending
    );
    [("compatibility.md", page), ("coverage.json", badge)]
}

fn mismatches(api: &Api, inventory: &Inventory) -> Vec<String> {
    let missing = api.keys().filter(|x| !inventory.contains_key(*x)).map(|x| format!("Not in the inventory: {x}"));
    let gone = inventory.keys().filter(|x| !api.contains_key(*x)).map(|x| format!("No longer in the library: {x}"));
    missing.chain(gone).collect()
}

/// What changed, and whether any of it is something the bridge uses.
fn report(before: &Api, after: &Api, inventory: &Inventory) -> (String, bool) {
    let status = |name: &str| inventory.get(name).map_or("new", |x| x.status.as_str());
    let bridged = |name: &str| status(name) == "complete";
    let added: Vec<_> = after.keys().filter(|x| !before.contains_key(*x)).collect();
    let removed: Vec<_> = before.keys().filter(|x| !after.contains_key(*x)).collect();
    let both: Vec<_> = before.iter().filter_map(|(name, old)| Some((name, old, after.get(name)?))).collect();
    let changed: Vec<_> = both.iter().filter(|(_, old, new)| old.signature != new.signature).collect();
    let deprecated: Vec<_> = both.iter().filter(|(_, old, new)| !old.deprecated && new.deprecated).collect();

    let mut text = String::new();
    let mut section = |title: &str, lines: Vec<String>| {
        if !lines.is_empty() {
            text += &format!("### {title} ({})\n\n{}\n\n", lines.len(), lines.join("\n"));
        }
    };
    section("Removed", removed.iter().map(|x| format!("- `{x}` ({})", status(x))).collect());
    section(
        "Changed",
        changed
            .iter()
            .map(|(x, old, new)| {
                format!("- `{x}` ({})\n  - before: `{}`\n  - now: `{}`", status(x), old.signature, new.signature)
            })
            .collect(),
    );
    section("Deprecated", deprecated.iter().map(|(x, ..)| format!("- `{x}` ({})", status(x))).collect());
    section("New", added.iter().map(|x| format!("- `{x}`: `{}`", after[*x].signature)).collect());
    if text.is_empty() {
        text = "The client API and the events did not change.\n".into();
    }
    let breaks = removed.iter().any(|x| bridged(x)) || changed.iter().any(|(x, ..)| bridged(x));
    (text, breaks)
}

fn scan(source: &Path) -> Result<Api, Failure> {
    let mut client = Vec::new();
    files(&source.join("src"), &mut client)?;
    let sources: Vec<_> = client.iter().map(|x| read(x)).collect::<Result<_, _>>()?;
    let mut api = methods(&sources);
    let events = read(&source.join("wacore/src/types/events.rs"))?;
    api.extend(variants(&events, "Event"));
    if !api.contains_key("Client::send") || !api.contains_key("Event::Messages") {
        return Err(format!("{} does not look like the source of whatsapp-rust.", source.display()).into());
    }
    Ok(api)
}

fn read(path: &Path) -> Result<syn::File, Failure> {
    syn::parse_file(&std::fs::read_to_string(path)?).map_err(|x| format!("{}: {x}", path.display()).into())
}

fn files(directory: &Path, found: &mut Vec<PathBuf>) -> Result<(), Failure> {
    let mut entries: Vec<_> = std::fs::read_dir(directory)?.map(|x| x.map(|x| x.path())).collect::<Result<_, _>>()?;
    entries.sort();
    for path in entries {
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        // Code that only the tests and the benchmarks of the library compile.
        if name.ends_with("tests") || name.starts_with("test_") || name.starts_with("bench_support") {
            continue;
        }
        if path.is_dir() {
            files(&path, found)?;
        } else if path.extension().is_some_and(|x| x == "rs") {
            found.push(path);
        }
    }
    Ok(())
}

/// The public methods of `Client` and of every handle one of them returns, such as `Groups<'_>`.
fn methods(sources: &[syn::File]) -> Api {
    let mut by_type: BTreeMap<String, Vec<(String, Entry, Option<String>)>> = BTreeMap::new();
    for item in sources.iter().flat_map(|x| flat(&x.items)) {
        let Item::Impl(block) = item else { continue };
        let Some(owner) = name_of(&block.self_ty) else { continue };
        if block.trait_.is_some() || hidden(&block.attrs) {
            continue;
        }
        for method in &block.items {
            let ImplItem::Fn(method) = method else { continue };
            if !matches!(method.vis, Visibility::Public(_)) || hidden(&method.attrs) || method.sig.receiver().is_none()
            {
                continue;
            }
            let handle = match &method.sig.output {
                ReturnType::Type(_, given) if method.sig.inputs.len() == 1 && borrows(given) => name_of(given),
                _ => None,
            };
            let entry = Entry { signature: spaced(&method.sig), deprecated: has(&method.attrs, "deprecated") };
            by_type.entry(owner.clone()).or_default().push((method.sig.ident.to_string(), entry, handle));
        }
    }
    let handles: BTreeSet<String> = by_type.get("Client").into_iter().flatten().filter_map(|x| x.2.clone()).collect();
    let handles: BTreeSet<String> = handles.into_iter().filter(|x| by_type.contains_key(x)).collect();
    let mut api = Api::new();
    for (owner, entries) in by_type {
        if owner != "Client" && !handles.contains(&owner) {
            continue;
        }
        for (name, entry, handle) in entries {
            // `client.groups()` itself does nothing: its methods are what counts.
            if owner != "Client" || handle.is_none_or(|x| !handles.contains(&x)) {
                api.insert(format!("{owner}::{name}"), entry);
            }
        }
    }
    api
}

fn variants(source: &syn::File, name: &str) -> Api {
    let list = flat(&source.items).into_iter().find_map(|x| match x {
        Item::Enum(found) if found.ident == name => Some(found),
        _ => None,
    });
    list.into_iter()
        .flat_map(|x| &x.variants)
        .filter(|x| !hidden(&x.attrs))
        .map(|x| {
            let signature = format!("{}{}", x.ident, x.fields.to_token_stream());
            let entry = Entry { signature: tidy(&signature), deprecated: has(&x.attrs, "deprecated") };
            (format!("{name}::{}", x.ident), entry)
        })
        .collect()
}

/// The items of a file, with those of its inline modules.
fn flat(items: &[Item]) -> Vec<&Item> {
    items
        .iter()
        .flat_map(|item| match item {
            Item::Mod(inner) if !hidden(&inner.attrs) => {
                inner.content.as_ref().map_or(vec![], |(_, items)| flat(items))
            }
            Item::Mod(_) => vec![],
            other => vec![other],
        })
        .collect()
}

fn name_of(given: &Type) -> Option<String> {
    match given {
        Type::Path(path) => path.path.segments.last().map(|x| x.ident.to_string()),
        _ => None,
    }
}

/// Whether the type is a handle over the client: `Groups<'_>`.
fn borrows(given: &Type) -> bool {
    let Type::Path(path) = given else { return false };
    let Some(last) = path.path.segments.last() else { return false };
    matches!(&last.arguments, syn::PathArguments::AngleBracketed(x)
        if x.args.len() == 1 && matches!(x.args[0], syn::GenericArgument::Lifetime(_)))
}

/// Not for applications: test code, and what the library leaves out of its documentation.
fn hidden(attributes: &[Attribute]) -> bool {
    attributes.iter().any(|x| {
        let text = x.meta.to_token_stream().to_string();
        x.path().is_ident("cfg") && !text.contains("not") && (text.contains("test") || text.contains("bench"))
            || x.path().is_ident("doc") && text.contains("hidden")
    })
}

fn has(attributes: &[Attribute], name: &str) -> bool {
    attributes.iter().any(|x| x.path().is_ident(name))
}

fn spaced(signature: &syn::Signature) -> String {
    tidy(&signature.to_token_stream().to_string())
}

/// The tokens come apart by spaces; joined as people write them, a report reads better.
fn tidy(tokens: &str) -> String {
    let mut text = tokens.split_whitespace().collect::<Vec<_>>().join(" ");
    for (apart, joined) in [
        (" (", "("),
        ("( ", "("),
        (" )", ")"),
        (" ,", ","),
        (",)", ")"),
        (" :: ", "::"),
        (" : ", ": "),
        ("& ", "&"),
        (" <", "<"),
        ("< ", "<"),
        (" >", ">"),
        ("- >", "->"),
        ("->", " ->"),
        ("  ", " "),
        ("[ ", "["),
        (" ]", "]"),
    ] {
        text = text.replace(apart, joined);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIBRARY: &str = r#"
        impl Client {
            pub fn send(&self, to: &Jid) -> Result<(), Error> { todo() }
            pub fn groups(&self) -> Groups<'_> { todo() }
            pub fn guess(&self) -> Option<Jid> { None }
            #[deprecated] pub async fn old(&self) {}
            #[doc(hidden)] pub fn internal(&self) {}
            #[cfg(test)] pub fn for_tests(&self) {}
            #[cfg(feature = "voip")] pub fn call(&self) {}
            pub fn new() -> Self { todo() }
            pub(crate) fn private(&self) {}
        }
        impl<'a> Groups<'a> { pub async fn leave(&self, jid: Jid) -> Result<(), Error> { todo() } }
        impl Unrelated<'_> { pub fn other(&self) {} }
        impl Drop for Client { fn drop(&mut self) {} }
        #[cfg(test)] mod tests { impl Client { pub fn hidden_too(&self) {} } }
        pub enum Event { Messages(Batch), #[doc(hidden)] Internal, Renamed { to: Jid } }
    "#;

    fn api(source: &str) -> Api {
        let file = syn::parse_file(source).unwrap();
        let mut api = methods(std::slice::from_ref(&file));
        api.extend(variants(&file, "Event"));
        api
    }

    fn listed(lines: &str) -> Inventory {
        inventory(&format!("{HEADER}\n{lines}")).unwrap()
    }

    #[test]
    fn it_lists_what_an_application_can_call_and_hear() {
        let api = api(LIBRARY);
        let names: Vec<&str> = api.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            [
                "Client::call",
                "Client::guess",
                "Client::old",
                "Client::send",
                "Event::Messages",
                "Event::Renamed",
                "Groups::leave"
            ]
        );
        assert!(api["Client::old"].deprecated);
        assert_eq!(api["Client::send"].signature, "fn send(&self, to: &Jid) -> Result<(), Error>");
        assert_eq!(api["Event::Messages"].signature, "Messages(Batch)");
    }

    #[test]
    fn a_change_breaks_only_when_it_touches_what_is_bridged() {
        let known = listed("Client::send\tcomplete\tSendAsync\nClient::guess\tpending\t-\n");
        let before = api(LIBRARY);
        assert_eq!(report(&before, &before, &known), ("The client API and the events did not change.\n".into(), false));

        let (text, breaks) = report(&before, &api(&LIBRARY.replace("pub fn guess", "pub fn sure")), &known);
        assert!(!breaks);
        assert!(text.contains("### Removed (1)\n\n- `Client::guess` (pending)"), "{text}");
        assert!(text.contains("### New (1)\n\n- `Client::sure`"), "{text}");

        let (text, breaks) = report(&before, &api(&LIBRARY.replace("to: &Jid)", "to: Jid)")), &known);
        assert!(breaks);
        assert!(text.contains("- `Client::send` (complete)\n  - before: `fn send(&self, to: &Jid)"), "{text}");

        let (text, breaks) =
            report(&before, &api(&LIBRARY.replace("pub fn send", "#[deprecated] pub fn send")), &known);
        assert!(!breaks);
        assert!(text.contains("### Deprecated (1)\n\n- `Client::send` (complete)"), "{text}");
    }

    #[test]
    fn the_inventory_must_match_the_library() {
        let api: Api = api(LIBRARY).into_iter().filter(|x| x.0.starts_with("Client::s")).collect();
        assert!(mismatches(&api, &listed("Client::send\tcomplete\tSendAsync\n")).is_empty());
        assert_eq!(
            mismatches(&api, &listed("Client::gone\texcluded\t-\n")),
            ["Not in the inventory: Client::send", "No longer in the library: Client::gone"]
        );
        for broken in
            ["Client::a\tdone\tX", "Client::a\tcomplete\t-", "Client::a\tpending\tX", "A\tpending\t-\nA\tpending\t-"]
        {
            assert!(inventory(&format!("header\n{broken}\n")).is_err(), "{broken}");
        }
    }

    #[test]
    fn a_newer_library_brings_pending_items_and_never_loses_a_bridged_one_in_silence() {
        let api = api(LIBRARY);
        let known = listed("Client::send\tcomplete\tSendAsync\nClient::gone\tpending\t-\n");
        let fresh = refreshed(&api, known).unwrap();
        assert_eq!(fresh.len(), api.len());
        assert_eq!((&*fresh["Client::send"].dotnet, &*fresh["Client::call"].status), ("SendAsync", "pending"));
        assert!(refreshed(&api, listed("Client::gone\tcomplete\tGoneAsync\n")).is_err());
    }

    #[test]
    fn the_page_and_the_badge_count_what_is_available() {
        let known =
            "Client::send\tcomplete\tSendAsync; SendTextAsync\nClient::call\tpending\t-\nClient::raw\texcluded\t-\n";
        let [(_, page), (_, badge)] = pages(&listed(known));
        assert!(page.contains("1 of the 2 methods and events"), "{page}");
        assert!(page.contains("## Client (1/2)\n"), "{page}");
        assert!(
            page.contains("| `send` | `SendAsync`, `SendTextAsync` |\n\nNot yet: `call`.\n\nLeft out: `raw`.\n"),
            "{page}"
        );
        assert!(badge.contains("\"message\":\"1/2\""), "{badge}");
    }
}
