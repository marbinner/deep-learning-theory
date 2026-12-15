---
type: paper
title: "Towards Combinatorial Interpretability of Neural Computation"
authors: [Micah Adler, Dan Alistarh, Nir Shavit]
year: 2025
venue: "arXiv preprint, 2025"
arxiv: "2504.08842"
summary: "Reads the computation of small trained networks off the signs of their weights through feature channel coding, and explains the breakdown of learning as the codes stop fitting the weight matrix."
review: draft
---

## What it shows

- Introduces combinatorial interpretability: the computation of a small network trained on a Boolean formula is read off the sign pattern of its weight matrices, without activations and without training autoencoders or transcoders (Sections 1 and 3).
- Defines feature channel coding, in which each computed feature is carried by a shared set of neurons — a code — and the computation happens on every neuron of the code; overlapping codes make the neurons polysemantic and the channels interfere (Section 3).
- Reports that a network trained by gradient descent on a disjunction of pairwise ANDs develops codes that closely resemble the explicit construction of [[adler2024complexity]], and that the trained formula can be reconstructed from the first-layer weight matrix alone when training generalizes (Sections 3.2 and 3.3).
- Reports that training error starts to accumulate when the number of clauses reaches the number of hidden neurons, at the point where the average number of coding rows per clause falls below about two, and gives a packing estimate of the number of coding patterns that matches the observed saturation (Sections 4.1, 4.2 and 4.5).
- Proposes a disentangled view of a deeper network, in which each weight matrix factors as a decode matrix times a compute-and-encode matrix, and demonstrates its first steps on small networks with an embedding layer and with several outputs (Sections 6 and 7).

## Limits

The results are about small networks — one hidden layer, up to 32 inputs, Boolean formulas — trained on synthetic data; the paper's framework for deeper networks is a proposal with preliminary demonstrations. The paper says that its analysis of the scaling law does not assume superposition and that the networks do not really achieve it, since the error starts to accumulate around the time the number of features passes the number of neurons (Section 4.2). The codes the trained networks find are not the exact binary codes of the construction, which the paper attributes to the peculiarities of gradient descent (Section 4.7).