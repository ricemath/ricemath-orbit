//! Given documentation drawings, verify safe markup and connections to the text.

use std::path::Path;
use std::process::Command;

#[test]
fn given_drawings_when_parsed_then_safe_accessible_and_connected() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The standard-library XML parser checks actual attributes, including namespaces.
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import pathlib
import re
import sys
import xml.etree.ElementTree as ET

root = pathlib.Path(sys.argv[1])
page = (root / 'docs/pages/functions.md').read_text()
images = sorted((root / 'docs/images').glob('*.svg'))
assert 1 <= len(images) <= 4, 'expected one to four drawings'
ns = '{http://www.w3.org/2000/svg}'
allowed = {'svg', 'title', 'desc', 'rect', 'g', 'path', 'text', 'tspan', 'line', 'polyline', 'polygon'}
for image in images:
    assert image.stat().st_size <= 40 * 1024, image
    svg = ET.parse(image).getroot()
    assert svg.tag == ns + 'svg', image
    for tag in ('title', 'desc'):
        node = svg.find(ns + tag)
        assert node is not None and ''.join(node.itertext()).strip(), (image, tag)
    assert svg.get('role') == 'img', image
    assert svg.get('aria-labelledby'), image
    ids = {node.get('id') for node in svg.iter() if node.get('id')}
    assert set(svg.get('aria-labelledby').split()) <= ids, image
    for node in svg.iter():
        assert node.tag.removeprefix(ns) in allowed, (image, node.tag)
        for key, value in node.attrib.items():
            local = key.rsplit('}', 1)[-1].lower()
            assert not local.startswith('on'), (image, key)
            assert local not in {'href', 'src', 'style'}, (image, key)
            assert 'url(' not in value.lower(), (image, value)
            assert '@' not in value, (image, value)
        if node.tag == ns + 'text':
            size = node.get('font-size', '').removesuffix('px')
            assert size and float(size) >= 12, (image, size)
    assert 'illustration, not to scale' in ''.join(svg.itertext()), image
    reference = re.search(r'!\[([^\]]+)\]\(\.\./images/' + re.escape(image.name) + r'\)', page)
    assert reference and len(reference.group(1).split()) >= 8, image
    assert '<image' not in image.read_text(), image
print(f'{len(images)} SVG: safe XML, accessible labels, text >= 12 px, working Markdown reference')
",
        ])
        .arg(root)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn given_call_map_when_images_unavailable_then_workflows_remain_in_text() {
    let page = include_str!("../docs/pages/functions.md");
    let section = page
        .split_once("## How the parts fit together\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    for workflow in [
        ["classical_to_state", "propagate", "state_to_classical"],
        [
            "eccentric_from_mean",
            "true_from_eccentric",
            "radius_at_true",
        ],
        ["parse_tle", "sgp4_init", "sgp4_propagate"],
    ] {
        let mut previous = 0;
        let explanation = section.split("**Drawing in words:**").nth(1).unwrap();
        for function in workflow {
            let target = format!("[`{function}`](#{function})");
            let position = explanation.find(&target).unwrap();
            assert!(position >= previous, "{function}: workflow order");
            previous = position;
            assert!(page.contains(&format!("\n### {function}\n")));
        }
    }
}

#[test]
fn given_plain_words_when_read_then_intro_and_topic_links_are_approachable() {
    let page = include_str!("../docs/pages/functions.md");
    let section = page
        .split_once("## In plain words\n")
        .unwrap()
        .1
        .split("\n## ")
        .next()
        .unwrap();
    let intro = section.trim_start().split("\n\n").next().unwrap();
    let sentences = intro.matches(". ").count() + usize::from(intro.ends_with('.'));
    assert!((1..=2).contains(&sentences));
    for label in ["What you can do with it", "Who uses it", "Main topics"] {
        let body = section
            .split_once(&format!("**{label}**"))
            .unwrap()
            .1
            .trim_start()
            .split("\n\n")
            .next()
            .unwrap();
        let bullets: Vec<_> = body.lines().collect();
        assert!(!bullets.is_empty());
        for bullet in bullets {
            assert!(bullet.starts_with("- "), "{label}: {bullet}");
            if label == "Main topics" {
                assert!(bullet.contains("https://en.wikipedia.org/wiki/"));
            }
        }
    }
}
