---
type: paper
title: "SGD Selects Initialization-Dependent Representation in Overparameterized ReLU Networks"
authors: [Nikos Tsikouras, Yorgos Pantis, Ahmed Mehdi Inane, Mehrab Hamidi, Ioannis Mitliagkas]
year: 2026
venue: "arXiv preprint"
arxiv: "2611.30467"
doi:
summary: "Proves that SGD on single examples of one fixed data set, from a small start, turns every ReLU unit to the line of a linear teacher, and that the start decides how much of the teacher each unit carries."
review: draft
---

## What it shows

A two-layer ReLU network without biases learns a linear teacher from Gaussian inputs. The data set is drawn once. Every step uses one example of it, drawn with replacement, and moves both layers.

- **Theorem 1**: from a small start every unit first turns to one of the two directions of the teacher, the one that the sign of its output weight selects. The network then grows and fits the teacher, and the units stay aligned until a given stopping time ([[SGD on single examples of a fixed sample turns every ReLU unit to the line of a linear teacher before it fits]]).
- **Theorem 2**: the share of the teacher that each unit carries at the end can be read off from the start ([[The start decides how SGD shares a linear teacher among the units of a ReLU network]]).
- **Corollary 2**: with two units, every network that equals the teacher has both units on its line. With four or more units there are networks that equal the teacher and in which every unit makes any given angle below a right angle with its direction. The alignment is therefore a choice of the training and not of the loss.
- **Section 6**: simulations with $n = 2000$ examples. The shares at the end and the shares predicted from the start have a correlation of at least $0.948$ on a logarithmic scale, for $d = 20$ and 4, 16 and 64 units.

## Limits

- The guarantee ends at a finite number of steps. That the same run converges afterwards is not shown (Section 7).
- The start is small. Its size is tied to the accuracy that is asked for, and so are the learning rate and the size of the data set.
- The teacher is a single linear function without label noise, and the inputs are isotropic Gaussian.
- The learning rate is of the order of the cube of the accuracy over the square of the dimension, up to logarithms, so the guarantee needs many passes over the data.
