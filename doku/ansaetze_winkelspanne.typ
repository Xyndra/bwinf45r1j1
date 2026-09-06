#import "@preview/dgs:0.0.1": *

== Ansätze zum Berechnen der Winkelspanne des Polygons

Beim Brechnen der Winkelspanne tritt folgendes Problem auf:

=== Berechnung der extremsten Winkel

Wählt man nur die äußersten Winkel ist es nicht eindeutig, in welche Richtung die
Winkelspanne verläuft, wie von folgender Abbildung demonstriert wird:

#dgs-canvas(
    x1: -10.5, y1: -10.5, x2: 10.5, y2: 10.5,
    width: 400pt, height: 400pt,
    objects: (
        dgs-circle(
            (0, 0), 10
        ),
        dgs-point("A", -7, -6, color: "red"),
        dgs-point("B", -7, 6, color: "blue"),
        dgs-point("C", 0, 0, color: "yellow"),
        dgs-arc(center: (0,0), "A", "B", direction: "CW", color: "yellow", fill: "#ffff0055"),
        dgs-polygon("A", (6, -5), (6, 5), "B", (7, 6.5), (7, -6.5), "A", color: "green", fill: "#00ff0055")
    )
)

Dieses Problem kann man jedoch umgehen, da ein Polygon das über mehr als die Hälfte der Pizza geht sowieso
das Teilen in zwei Hälften unmöglich macht. Daher kann man einfach überprüfen, ob der Mittelpunkt der Pizza
innerhalb des Convex-Hulls des Polygons liegt.

Man darf jedoch nicht einfach nur die größten und kleinsten Winkel wählen, da ansonsten etwas wie
in folgender Abbildung passiert:

#image("wrong_wrap.png", width: 10cm)

Deshalb sollte man wenn $Delta theta> 180°$ ($=>$ geht über die Grenze) für das "Minimum" stattdessen das
Maximum aller $theta < 0$ und für das "Maximum" stattdessen das Minimum aller $theta > 0$.

=== Aufsummieren der einzelnen Winkel

Verbindungen zwischen den Punkten des Polygons bilden zusammen mit dem Ursprung ein Dreieck, für welches der
Winkel eindeutig ist.

#dgs-canvas(
    x1: -10.5, y1: -10.5, x2: 10.5, y2: 10.5,
    width: 400pt, height: 400pt,
    objects: (
        dgs-circle(
            (0, 0), 10
        ),
        dgs-point("A", -7, -6, color: "red"),
        dgs-point("B", 6, -5, color: "blue"),
        dgs-point("C", 0, 0, color: "yellow"),
        dgs-polygon("A", (6, -5), (6, 5), (-7, 6), (7, 6.5), (7, -6.5), color: "green", fill: "#00ff0055"),
        dgs-polygon("A", "B", "C", color: "yellow", fill: "#ffff0055"),
    )
)

Für diese muss man dann die Richtung berücksichtigen, und für jede Verbindung zusammenrechnen.

#line(stroke: 1pt + gray, length: 100%)

Ich habe mich für die erste Variante entschieden, da sie einfacher zu implementieren ist und es keinen
offensichtlichen Vorteil bei der zweite Variante zu geben scheint.

Im Nachhinein bin ich auch noch auf eine andere Varianten gestoßen, bei der man die größte freie
Winkelspanne sucht, welche jedoch nicht zwingend besser zu seien scheint und bei der nicht direkt offensichtlich ist,
dass es keine Edgecases wie bei der ersten Variante gibt.

#line(stroke: 1pt + gray, length: 100%)
