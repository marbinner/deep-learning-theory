---
type: paper
title: "On-line learning in soft committee machines"
authors: [David Saad, Sara A. Solla]
year: 1995
venue: "Physical Review E 52(4), 4225"
doi: 10.1103/PhysRevE.52.4225
summary: "Equations of motion for the overlaps of a soft committee machine trained on-line by gradient descent, obtained for general teacher and student widths and applied to realizable, over-realizable and unrealizable learning."
review: draft
---

## What it shows

The source writes the number of student hidden units as `K` and of teacher hidden units as `M`. This wiki reserves `$K$` for a kernel, so the student width is written $K_1$ here.

> [!notation]
> - $M$ — the number of hidden units of the teacher.
> - $K_1$ — the number of hidden units of the student. Here it counts units, not a kernel.

- Studies on-line learning in two-layer networks within the framework of statistical mechanics: a fully connected committee machine with $K_1$ hidden units is trained by gradient descent to perform a task defined by a teacher committee machine with $M$ hidden units acting on randomly drawn inputs.
- Derives, by a direct averaging over the activation of the hidden units, a set of first-order differential equations for the dynamical evolution of the overlaps among the hidden units, from which the generalization error can be computed; the equations are obtained analytically for general $K_1$ and $M$ (publisher's abstract).
- Uses the equations to study a variety of realizable, over-realizable and unrealizable learning scenarios — a student with as many, more, or fewer hidden units than the teacher — and to analyze the role of the learning rate in controlling the evolution and convergence of the learning process (publisher's abstract).

## Limits

- The result is a statistical-mechanics description: the equations of motion follow from a direct averaging over the activation of the hidden units (publisher's abstract), which the abstract does not state to be exact in any limit; the note has no passage of the paper that says when the approximation holds.
- The abstract of the published paper is all that the identifier resolves to; the full text was not opened for this note, and the settings and findings above are those the abstract states.