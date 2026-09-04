#import "@preview/dgs:0.0.1": *

#set page(width: auto, height: auto, margin: 0pt)

#let raw = read("output.txt")
#let lines = raw.split("\n").filter(l => l.trim() != "")
#let num-re = regex("-?\\d+(\\.\\d+)?([eE][+-]?\\d+)?")
#let nums(s) = s.matches(num-re).map(m => float(m.text))
#let pairs(ns) = range(0, ns.len(), step: 2).map(i => (ns.at(i), ns.at(i + 1)))

// Belag-Zeile `[[(x,y), ...], [...]]` -> ein Polygon pro [...]‐Block.
#let tops(line) = {
  let s = line.trim()
  let inner = s.slice(1, s.len() - 1).trim()
  if inner == "" { return () }
  inner.split("], [").map(chunk => {
    let c = chunk.trim()
    if c.starts-with("[") { c = c.slice(1) }
    if c.ends-with("]") { c = c.slice(0, c.len() - 1) }
    pairs(nums(c))
  })
}

// Die 5 stdout-Zeilen des Rust-Programms.
#let tops-a = tops(lines.at(0))
#let tops-b = tops(lines.at(1))
#let segs-a = pairs(nums(lines.at(2)))
#let segs-b = pairs(nums(lines.at(3)))
#let free = pairs(nums(lines.at(4)))
#let cuts = nums(lines.at(5))

// Uniform auf den Einheitskreis skalieren: winkeltreu, Spannen bleiben gleich.
#let norm(p) = calc.sqrt(p.at(0) * p.at(0) + p.at(1) * p.at(1))
#let flat-a = if tops-a == () { () } else { tops-a.join() }
#let flat-b = if tops-b == () { () } else { tops-b.join() }
#let max-n = (flat-a + flat-b).fold(1.0, (m, p) => calc.max(m, norm(p)))
#let sc(p) = (p.at(0) / max-n, p.at(1) / max-n)

#let polys(ts, color, fill) = ts.map(t => dgs-polygon(..t.map(sc), color: color, fill: fill))

// Schnittwinkel als Strahlen vom Mittelpunkt bis zum Canvas-Rand.
// Richtung (cos a, sin a), skaliert bis |x| = 1.25 oder |y| = 1.25.
#let cut-lines(angles, color) = angles.map(a => {
  let c = calc.cos(a)
  let s = calc.sin(a)
  let t = 1.25 / calc.max(calc.abs(c), calc.abs(s))
  dgs-line((0, 0), (t * c, t * s), color: color)
})

// Winkelspannen als Sektoren auf dem Einheitskreis (CCW von start nach end).
#let sectors(segs, prefix, color, fill) = {
  let pts = ()
  let arcs = ()
  for (i, s) in segs.enumerate() {
    let na = prefix + str(i) + "a"
    let nb = prefix + str(i) + "b"
    pts.push(dgs-point(na, calc.cos(s.at(0)), calc.sin(s.at(0)), color: color))
    pts.push(dgs-point(nb, calc.cos(s.at(1)), calc.sin(s.at(1)), color: color))
    arcs.push(dgs-arc(center: (0, 0), na, nb, direction: "CCW", color: color, fill: fill))
  }
  (..pts, ..arcs)
}

#dgs-canvas(
  x1: -1.25, y1: -1.25, x2: 1.25, y2: 1.25,
  width: 400pt, height: 400pt,
  objects: (
    dgs-circle((0, 0), 1),
    dgs-point("C", 0, 0, color: "yellow"),
    ..sectors(segs-a, "A", "red", "#ff000055"),
    ..sectors(segs-b, "B", "blue", "#0000ff55"),
    ..sectors(free, "F", "green", "#00ff0055"),
    ..cut-lines(cuts, "yellow"),
    ..polys(tops-a, "red", "#ff000033"),
    ..polys(tops-b, "blue", "#0000ff33"),
  )
)
