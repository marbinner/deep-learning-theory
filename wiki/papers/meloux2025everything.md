---
type: paper
title: "Everything, Everywhere, All at Once: Is Mechanistic Interpretability Identifiable?"
authors: [Maxime Méloux, Silviu Maniu, François Portet, Maxime Peyrard]
year: 2025
venue: "The Thirteenth International Conference on Learning Representations (ICLR 2025)"
arxiv: "2502.20914"
summary: Tests whether mechanistic interpretability criteria give a unique explanation, finding many incompatible circuits, interpretations, algorithms and subspaces in small MLPs on Boolean functions.
review: draft
---

## What it shows

- Defines the **identifiability of an explanation** as the property that a unique explanation is valid under fixed standards of validity, and calls two explanations incompatible when they share the explanatory goal and simplification strategy but posit different computational abstractions: a different algorithm, or the same algorithm in different subspaces (Section 2.4).
- Studies the two strategies **where-then-what**, which finds a circuit first and interprets it, and **what-then-where**, which starts from candidate algorithms and looks for causally aligned subspaces (Section 2.3).
- Trains a small multilayer perceptron with two hidden layers of size 3 on XOR, enumerates all circuits exhaustively and searches interpretations and mappings extensively (testing two candidate algorithms) (Section 3). It finds 85 perfect circuits with an average of 535.8 logic-gate interpretations per circuit, 159 perfect minimal mappings for two candidate algorithms, and 159 + 45,543 computational abstractions in total, most of them incompatible (Section 3 and Figure 2).
- Repeats the experiment across hidden widths $k = 2$ to $5$ and numbers of target logic gates (Sections 4.1.1 and 4.1.2). The median number of computational abstractions grows from 38 to 910,000 in the circuit-first search and from 8 to 3,700 in the algorithm-first search as $k$ grows from 2 to 5; fewer than 2% of networks have exactly one valid minimal mapping and none has exactly one circuit interpretation (Section 4.1.1 and Figure 3).
- Finds 3,209 valid circuits in an MLP of layer sizes (784, 128, 128, 3, 3, 3, 1) trained on a binary subset of MNIST when the circuit search is run on the extracted last three layers, and argues that at least that many valid circuits exist in the full network when the first part contains any (Section 4.3).

## Limits

The exhaustive enumeration is on small multilayer perceptrons trained on Boolean functions; on a reduced MNIST model the circuit search is run only on the extracted last three layers, yielding 3,209 valid circuits, while the paper says explicitly that its toy models differ from large language models and that it is open whether the problem persists at larger scale (Section 5.4). The circuit search on the larger model cannot enumerate circuits in its first half; it finds 3,209 valid circuits in the extracted last three layers, so the full network has no valid circuit if the first half contains none and at least 3,209 if the first half contains any (Section 4.3). The paper discusses pragmatic criteria that do not require uniqueness and does not prove that no stricter criterion could restore it.
