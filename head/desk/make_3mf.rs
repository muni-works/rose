use std::collections::HashMap;
use std::fs;
use std::io::{BufWriter, Write};
use std::process::Command;

struct IndexedMesh {
    name: &'static str,
    verts: Vec<[f32; 3]>,
    tris: Vec<[u32; 3]>,
    size: [f32; 3],
}

fn read_binary_stl(path: &str, name: &'static str) -> IndexedMesh {
    let data = fs::read(path).expect("read stl");
    assert!(data.len() >= 84);
    let n_tris = u32::from_le_bytes(data[80..84].try_into().unwrap()) as usize;
    assert_eq!(data.len(), 84 + n_tris * 50);

    let mut raw_tris = Vec::with_capacity(n_tris);
    let (mut min_v, mut max_v) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    for i in 0..n_tris {
        let base = 84 + i * 50 + 12; // skip normal
        let mut tri = [[0.0_f32; 3]; 3];
        for v in 0..3 {
            for k in 0..3 {
                let off = base + v * 12 + k * 4;
                let val = f32::from_le_bytes(data[off..off + 4].try_into().unwrap());
                tri[v][k] = val;
                min_v[k] = min_v[k].min(val);
                max_v[k] = max_v[k].max(val);
            }
        }
        raw_tris.push(tri);
    }

    let cx = 0.5 * (min_v[0] + max_v[0]);
    let cy = 0.5 * (min_v[1] + max_v[1]);
    let z0 = min_v[2];

    let mut vmap: HashMap<(i64, i64, i64), u32> = HashMap::with_capacity(n_tris);
    let mut verts: Vec<[f32; 3]> = Vec::new();
    let mut tris: Vec<[u32; 3]> = Vec::with_capacity(n_tris);

    for tri in raw_tris {
        let mut idx = [0u32; 3];
        for (vi, p) in tri.iter().enumerate() {
            let q = [p[0] - cx, p[1] - cy, p[2] - z0];
            let key = (
                (q[0] as f64 * 10000.0).round() as i64,
                (q[1] as f64 * 10000.0).round() as i64,
                (q[2] as f64 * 10000.0).round() as i64,
            );
            idx[vi] = *vmap.entry(key).or_insert_with(|| {
                let id = verts.len() as u32;
                verts.push(q);
                id
            });
        }
        if idx[0] != idx[1] && idx[1] != idx[2] && idx[2] != idx[0] {
            tris.push(idx);
        }
    }

    IndexedMesh {
        name,
        verts,
        tris,
        size: [max_v[0] - min_v[0], max_v[1] - min_v[1], max_v[2] - min_v[2]],
    }
}

fn main() {
    let dir = "/tmp/skul-opt03-cad";
    let parts = [
        (read_binary_stl(&format!("{dir}/skul3-shell.stl"), "skul3-shell"), [72.0_f32, 128.0]),
        (read_binary_stl(&format!("{dir}/skul3-spine.stl"), "skul3-spine"), [198.0_f32, 72.0]),
        (read_binary_stl(&format!("{dir}/skul3-backplate.stl"), "skul3-backplate"), [196.0_f32, 186.0]),
    ];

    // Verify 256x256 P1S plate bounds and pairwise non-overlap
    let mut boxes = Vec::new();
    for (m, [tx, ty]) in &parts {
        let x0 = tx - 0.5 * m.size[0];
        let x1 = tx + 0.5 * m.size[0];
        let y0 = ty - 0.5 * m.size[1];
        let y1 = ty + 0.5 * m.size[1];
        assert!(x0 >= 5.0 && x1 <= 251.0 && y0 >= 5.0 && y1 <= 251.0, "{} out of 256x256 plate!", m.name);
        println!(
            "{}: {} verts, {} tris | plate X[{:.1}..{:.1}] Y[{:.1}..{:.1}] Z[0.0..{:.1}]",
            m.name, m.verts.len(), m.tris.len(), x0, x1, y0, y1, m.size[2]
        );
        boxes.push((m.name, x0, x1, y0, y1));
    }
    for i in 0..boxes.len() {
        for j in (i + 1)..boxes.len() {
            let (na, ax0, ax1, ay0, ay1) = boxes[i];
            let (nb, bx0, bx1, by0, by1) = boxes[j];
            let ox = (ax1.min(bx1) - ax0.max(bx0)).max(0.0);
            let oy = (ay1.min(by1) - ay0.max(by0)).max(0.0);
            assert!(ox == 0.0 || oy == 0.0, "overlap between {} and {}!", na, nb);
        }
    }

    let stage = "/tmp/skul-opt03-cad/3mf_stage";
    let _ = fs::remove_dir_all(stage);
    fs::create_dir_all(format!("{stage}/_rels")).unwrap();
    fs::create_dir_all(format!("{stage}/3D")).unwrap();

    fs::write(
        format!("{stage}/[Content_Types].xml"),
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>
"#,
    )
    .unwrap();

    fs::write(
        format!("{stage}/_rels/.rels"),
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>
"#,
    )
    .unwrap();

    let model_path = format!("{stage}/3D/3dmodel.model");
    let mut w = BufWriter::new(fs::File::create(&model_path).unwrap());
    writeln!(w, r#"<?xml version="1.0" encoding="UTF-8"?>"#).unwrap();
    writeln!(w, r#"<model unit="millimeter" xml:lang="en-US" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">"#).unwrap();
    writeln!(w, r#"  <metadata name="Title">Skul v3 Option A (all parts)</metadata>"#).unwrap();
    writeln!(w, r#"  <resources>"#).unwrap();
    for (i, (m, _)) in parts.iter().enumerate() {
        let oid = i + 1;
        writeln!(w, r#"    <object id="{}" name="{}" type="model">"#, oid, m.name).unwrap();
        writeln!(w, r#"      <mesh>"#).unwrap();
        writeln!(w, r#"        <vertices>"#).unwrap();
        for v in &m.verts {
            writeln!(w, r#"          <vertex x="{:.4}" y="{:.4}" z="{:.4}"/>"#, v[0], v[1], v[2]).unwrap();
        }
        writeln!(w, r#"        </vertices>"#).unwrap();
        writeln!(w, r#"        <triangles>"#).unwrap();
        for t in &m.tris {
            writeln!(w, r#"          <triangle v1="{}" v2="{}" v3="{}"/>"#, t[0], t[1], t[2]).unwrap();
        }
        writeln!(w, r#"        </triangles>"#).unwrap();
        writeln!(w, r#"      </mesh>"#).unwrap();
        writeln!(w, r#"    </object>"#).unwrap();
    }
    writeln!(w, r#"  </resources>"#).unwrap();
    writeln!(w, r#"  <build>"#).unwrap();
    for (i, (_, [tx, ty])) in parts.iter().enumerate() {
        let oid = i + 1;
        writeln!(w, r#"    <item objectid="{}" transform="1 0 0 0 1 0 0 0 1 {:.3} {:.3} 0"/>"#, oid, tx, ty).unwrap();
    }
    writeln!(w, r#"  </build>"#).unwrap();
    writeln!(w, r#"</model>"#).unwrap();
    w.flush().unwrap();

    let out_3mf = format!("{dir}/skul3-option-a.3mf");
    let _ = fs::remove_file(&out_3mf);
    let status = Command::new("zip")
        .args(["-q", "-r", &out_3mf, "[Content_Types].xml", "_rels", "3D"])
        .current_dir(stage)
        .status()
        .expect("zip 3mf");
    assert!(status.success(), "zip failed");
    let _ = fs::remove_dir_all(stage);
    println!("wrote {}", out_3mf);
}
