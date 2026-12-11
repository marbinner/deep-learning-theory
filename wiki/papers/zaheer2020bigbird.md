---
type: paper
title: "Big Bird: Transformers for Longer Sequences"
authors: [Manzil Zaheer, Guru Guruganesh, Avinava Dubey, Joshua Ainslie, Chris Alberti, Santiago Ontanon, Philip Pham, Anirudh Ravula, Qifan Wang, Li Yang, Amr Ahmed]
year: 2020
venue: "Neural Information Processing Systems (NeurIPS) 2020"
arxiv: "2007.14062"
summary: Introduces BigBird, a sparse attention that combines random, sliding-window and global attention, proves that it is a universal approximator and Turing complete, and reports gains on long-sequence language and genomics tasks.
review: draft
---

## What it shows

- Defines BigBird attention: each query attends to `r` random keys, to `w/2` tokens on each side of its position and to `g` global tokens, which gives a number of inner products linear in the sequence length (Section 2, Eq. (AT)).
- Proves that a transformer whose sparse attention is defined by any graph containing the star graph is a universal approximator of continuous sequence-to-sequence functions on a compact domain (Theorem 1, Section 3.2).
- Proves that a sparse attention mechanism using `O(n)` inner products makes the class of transformer networks Turing complete, under the precision assumptions of the earlier Turing-completeness result it builds on (Theorem 3, Appendix B.2).
- Proves a lower bound under the Orthogonal Vectors Conjecture: a task that a single layer of full attention solves needs `\tilde{\Omega}(n^{1-o(1)})` layers for any sparse-attention graph with `\tilde{O}(n)` edges (Proposition 1, Section 3.4); Proposition 2 in Appendix C states the version for sparse-attention networks with `H = O(d)` heads, head size `O(d)` and hidden size `O(d)`.
- Reports that the pattern handles sequences up to eight times longer than full attention on similar hardware, and reports state-of-the-art results on several question answering and summarization datasets, with third place on HotpotQA by F1 (Table 3), as well as masked-language-model pretraining and genomics experiments (Sections 4 and 5).
- Reports that random attention and window attention alone were not sufficient to match BERT-like performance, and that adding global tokens was needed (Section 2).

## Limits

- The lower bound shows that sparse attention is not as powerful as full attention in depth: on the furthest-vector task of the paper it needs polynomially more layers, so the universality and Turing-completeness results do not make the sparse pattern a replacement at equal depth.
- The Turing-completeness result assumes arbitrary precision, as the result it builds on does; without it a transformer is a finite-state machine.
- The empirical results are for the model sizes, sequence lengths and datasets of the paper's experiments, and the numbers of random keys, window positions and global tokens and the block implementation are settings of those experiments rather than parts of the definition.
