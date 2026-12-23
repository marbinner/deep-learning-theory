---
type: paper
title: "The Modern Mathematics of Deep Learning"
authors: [Julius Berner, Philipp Grohs, Gitta Kutyniok, Philipp Petersen]
year: 2021
venue: "arXiv preprint"
arxiv: "2105.04026"
summary: "A survey of the mathematics of deep learning. It contains a short proof that every wide two-layer ReLU network is close to one percent of its units with new output weights."
review: draft
---

## What it shows

- **Proposition 6.2** (Carathéodory pruning). A two-layer ReLU network has $N\ge100$ units and one output, its inputs lie in the unit ball, and for each unit the norm of the input weights and the bias are at most $\frac12$. Then some set of at most $\frac N{100}$ units with their old input weights and new output weights has a function at the distance of at most $15\,\lVert a\rVert_1/\sqrt N$ from that of the network, in the mean square for a given distribution of inputs. Here $a$ is the vector of the output weights of the wide network.
- **The proof** applies the fact that a point in the convex hull of a bounded set of a Hilbert space is approximated by $k$ points of the set up to an error of the order $k^{-1/2}$. The survey calls it the Carathéodory lemma. In [[barron1993universal]] the same fact is credited to Maurey.

## Limits

- The proposition is about one function. It says nothing about the training of the small network.
- The survey says that its argument is inspired by a finer result for deep networks of other authors, which was not read for this note.
- What is said here was read in version 2 on arXiv, of February 2023: Section 6.5 only. The other parts of the survey were not read for this note.

> [!notation]
> - $N$ — the number of units; the paper writes `n`.
> - $a$ — the vector of the output weights, one for each unit.
