---
type: paper
title: "Graph Neural Networks are Dynamic Programmers"
authors: ["Andrew Dudzik", "Petar Veličković"]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2203.15544"
summary: Writes message-passing network and dynamic-program updates as one integral transform, and derives an edge-centric architecture equivalent to or outperforming the baseline up to standard error out of distribution on the CLRS benchmark.
review: draft
---

## What it shows

- Reads both sides of the comparison as one abstract object: the three steps of an integral transform, a pullback, an argument pushforward and a message pushforward along a polynomial span, which a dynamic program and a message-passing network instantiate by a different choice of the sets and of the value space; the paper conjectures that the transform can be described as a polynomial functor (Sections 3 and 4, Appendix D).
- Derives one step of the Bellman-Ford algorithm, including its update with a minimum over the neighbours, from the polynomial span of the algorithm over the min-plus semiring of the extended naturals, with a bias function that is constant zero in practice and needed for the argument pushforward (Section 5, Eq. (4)).
- Notes that the message pushforward corresponds to using a maximum aggregation in a network and the argument pushforward to concatenating the arguments of a message and passing them through a linear function, which explains earlier proposals such as max-aggregating reasoners (Section 5).
- Writes the update of a message-passing network as an integral transform with one extra network step on the messages, so that one template accounts for both a dynamic program and a network update rule (Section 6).
- Proposes one architecture variant, `V3`, which materialises order-three messages against the `V2` baseline of Diagram 7, and reports out-of-distribution test scores on six CLRS algorithms: the `V3` variant is equivalent to or outperforms the `V2` baseline on every edge-centric algorithm up to standard error, with an average of 39.43% against 35.24% for the large models and 36.23% against 33.57% for the small ones (Section 7, Table 1).
- Reports the same comparison at a larger scale, 27 CLRS algorithms with 96-dimensional embeddings and the PGN processor: an average improvement of $4.44\% \pm 1.06$ on the edge-centric algorithms and $1.01\% \pm 0.11$ on the others (Section 7, Table 2).
- Reports that the in-distribution picture can be misleading, since the baseline sometimes matches the variant in distribution and loses out of distribution, and reads this against the observation that in-distribution many classes of GNN can fit a target function while stronger alignment is needed to extrapolate (Appendix E).

## Limits

The connection between the two sides is a correspondence of diagrams, not a theorem about learning: the paper states no sample complexity bound of its own, and quotes the sample complexity claim of [[xu2019whatchan]] as prior work. Its own evidence is the out-of-distribution scores on the CLRS benchmark at two model scales, with standard errors over the seeds of the benchmark code. The experiments use the data generation and the base models of that benchmark unchanged, so the comparison is between two message-passing variants and not over architectures.
