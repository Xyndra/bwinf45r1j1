#import "template.typ": conf
#import "@preview/merman:0.3.0": mermaid
#import "@preview/dgs:0.0.1": *

#show: conf.with(
  title: "Junioraufgabe 1: Halb und Halb",
)

= Lösungsidee

Da alle Punkte um den Ursprung orientiert sind und für die Aufgabenstellung nur die Winkel relevant sind, kann
man die Punkte in ein Polar-Koordinatensystem umrechnen.

$ theta &= arctan(y/x) $

Anschließend wird eine Winkelspanne berechnet.

#include "ansaetze_winkelspanne.typ"

Wenn man diese Winkelspannen miteinander kombiniert und invertiert, kann man alle unbelegten Spannen der Pizza berechenen.

Bei zwei gegenüberliegenden (entlang des Ursprungs) unbelegten Spannen, kann man die Pizza dort in zwei Hälften teilen. Diese finde ich durch eine Rotation aller negativen Winkel um 180°, wonach man Überschneidung
berechnen kann. Sollte eine Spanne sowohl in der positiven als auch in der negativen Hälfte liegen, kann man einfach die Spanne in zwei Teile aufteilen.

Sollte es keine zwei überlappenden Spannen geben, kann man die Pizza nicht in zwei Hälften teilen.

Für jede Halbierungsmöglichkeit gilt es dann (wieder anhand der Winkel) zu überprüfen, ob die Beläge dadurch
separiert werden. Nur wenn dies der Fall ist, wird die Anforderung erfüllt.
