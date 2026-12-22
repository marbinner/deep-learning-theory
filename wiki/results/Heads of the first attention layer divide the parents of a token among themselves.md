---
type: result
summary: In three examples of sequences whose tokens have two or three parents, two-layer attention models with as many heads as parents, trained from small random weights, end with each first-layer head attending to a different parent.
rigor: empirical
provenance: published
source: "[[nichani2024transformers]]"
locator: "Section 6, Figure 5; Appendix C, Figure 7"
assumes: ["[[Random sequences with several causal parents per token]]", "[[Disentangled transformer]]", "[[Adam]]", "[[Small independent Gaussian attention matrices]]"]
unreported: [objective, regime]
architectures: ["[[Transformers]]"]
about: ["[[Specialization of attention heads]]", "[[Training dynamics of attention]]"]
review: draft
---

Train a two-layer [[Disentangled transformer|disentangled transformer]] on [[Random sequences with several causal parents per token|random sequences in which every token has $k$ parents]], with $k$ heads in each layer, by [[Adam]] from [[Small independent Gaussian attention matrices|small random attention matrices]]. The source shows three examples: the two positions just before ($k=2$), the previous position together with position $\lfloor(i-1)/2\rfloor$ for a token at position $i$ ($k=2$), and the three positions just before ($k=3$). In each of them, every head of the first layer ends up attending to one of the parents, and different heads take different parents.

```quote
We train two-layer disentangled transformers on these tasks with $k$ heads in each layer. On the right, we plot the first layer attention matrices, [...] We see that each attention head learns a single set of parents in the causal graph $\mathcal{G}$, which agrees with our Construction 2.
```

## Method

Empirical. The finding is read off plots of the trained attention matrices of the first layer. The rows of the transition rule are Dirichlet draws with parameter 1. Adam has learning rate 0.01, and the entries of the attention matrices start as independent Gaussians with standard deviation 0.01 (Appendix C). For these runs the source does not state the loss, the alphabet size, the length of the sequences or the number of runs.

## Remarks

- **The random start is there to tell the heads apart.** The source says that it was necessary to break the symmetry between the heads. With one head per layer it starts from zero.
- **No theorem.** The source constructs weights in which the first head attends to the first parent, the second head to the second, and so on (Construction 2). It does not prove that training finds them. It names the training of several heads as a question for future work (Section 6).
- The number of heads equals the number of parents in all three examples. What happens with more heads or fewer is not reported.
