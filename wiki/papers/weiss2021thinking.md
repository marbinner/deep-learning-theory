---
type: paper
title: "Thinking Like Transformers"
authors: [Gail Weiss, Yoav Goldberg, Eran Yahav]
year: 2021
venue: "International Conference on Machine Learning (ICML 2021)"
arxiv: "2106.06981"
summary: Proposes RASP, a programming language for the transformer encoder, gives a compilation of its programs to attention heads and layers, and reports transformers trained on the tasks.
review: draft
---

## What it shows

- Defines RASP (Restricted Access Sequence Processing Language): a language of sequence operators (s-ops) built from elementwise operations and from the primitives `select`, `aggregate` and `selector_width`, whose programs compute a sequence of the same length as the input (Section 3).
- Gives a compilation of a RASP program to a transformer: each aggregation becomes an attention head placed after all of its inputs, and each elementwise operation becomes a feed-forward operation placed at the earliest layer that holds its inputs, so a program yields an upper bound on the number of layers and heads a transformer needs (Section 3.1, Section 6).
- Writes RASP programs for reverse, histograms, double histograms, sorting, most-frequent tokens and Dyck-$i$ prefix classification, and reports transformers trained at the size each program compiles to: the best of four per task reaches 95.99% to 100% test accuracy on the eight tasks, and the attention patterns match or partly match the compiled ones on five of them, four of the five only partially (Section 5, Table 1).
- Reports that reducing the number of layers or heads below the compiled size lowers accuracy on most tasks, with several reduced transformers failing completely (Section 5, Table 2).
- Uses RASP to argue that attention restricted to $o(n\log n)$ operations loses expressive power, since sorting is known to require $\Omega(n\log n)$ operations in the input length, and to explain the ordering of sublayers that Press et al. (2020) found to matter (Section 4).
- Gives RASP programs that decide Dyck-$k$ prefix classification for every $k$ with a fixed number of layers and heads, extending the construction of Bhattamishra et al. (2020) (Section 4, Appendix B, Figure 8).

## Limits

The compilation is described at the level of information flow: the paper says that a full compilation to concrete transformer weights, including the MLP weights for the elementwise operations, is beyond its scope (Section 3.1). The experiments train transformers on synthetic sequence tasks with sequences of length 0 to 100, and the bound is checked against the best of four trained models per task, not proved tight for every task. The accuracy of a trained transformer is evidence that the compiled size suffices, not that training finds the compiled program; the paper reports attention patterns that match on some tasks and not on others, and it does not claim that trained weights equal the compiled solution. The argument about restricted attention uses a lower bound on sorting that the paper cites rather than proves.
