---
type: result
summary: "A kernel method that treats all relabelings of the residues alike has at least half the expected squared loss of the zero predictor on modular addition, unless its training set is a constant fraction of all points."
rigor: proved
kind: theorem
provenance: published
source: "[[mohamadi2024why]]"
locator: "Theorems 3.4 and 4.3; Appendix D, Theorems D.1 and D.2"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Kernel regression with a fixed kernel]]", "[[Squared loss]]"]
independent-of: [initialization]
uses: ["[[Neural tangent kernel (definition)]]"]
about: ["[[Grokking]]"]
supports: ["[[Grokking arises when a network first fits in the lazy regime and leaves it late]]", "[[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]]"]
models: ["[[Modular arithmetic tasks]]"]
review: draft
---

There is a constant $C > 0$ such that the following holds for modular addition with every modulus $P \ge 2$. Take a method that chooses a positive semidefinite kernel, at random or not, before it sees the data. It predicts with a weighted sum of the kernel at the $n$ training points, with weights that may depend on the data in any way. Suppose that the method is equivariant to permutations: if the residues are relabeled, by a separate permutation for each of the two summands and for the result, then the distribution of its predictions is relabeled in the same way. Draw the training points independently and uniformly.

- **Classification form.** The input is a pair, the output is a vector of $P$ scores, and the kernel takes values in the $P \times P$ matrices. If $n < C P^2$, the expected squared loss over all pairs is at least half that of the predictor that is always zero.
- **Regression form.** The input is a triple $(a, s, c)$, and the target is $P$ if $a + s \equiv c \pmod P$ and $0$ otherwise. If $n < C P^3$, the same bound holds over all triples.

```quote
[...] any such kernel predictor needs at least $n=\Omega(p^{3})$, or equivalently $\frac{n}{N}=\Omega(1)$, to generalize on the modular addition task; otherwise it cannot do substantially better than the trivial all-zero predictor. [...] There exists a constant $C>0$ such that for any $p\geq 2$, training data size $n<Cp^{3}$, and any permutation-equivariant kernel method $\mathcal{A}$, it holds that [...] There exists a constant $C>0$ such that for any training data size $n<Cp^{2}$ and any kernel method $\mathcal{A}$ which is input-output permutation-equivariant (with respect to $\mathcal{G}_{\mathcal{X},\mathcal{Y}}$), it holds that [...] It is worth emphasizing, however, that a large $\ell_{2}$ loss does not necessarily imply a large classification error.
```

> [!notation]
> - $C$ — the constant of the theorem, the same for every modulus and every kernel.
> - $a$, $s$, $c$ — the three residues of an input in the regression form.

## Proof

In Appendix D of the source. By equivariance, the expected loss on the true task equals its average over all tasks that arise from it by permuting the residues in each position. For a fixed training set, every predictor of the method lies in the span of $n$ functions, the kernel at the $n$ training points. A space of so small a dimension cannot be close to most of the permuted tasks, and the source bounds the average distance from below. The classification form follows from the regression form when each pair is read as $P$ triples.

The appendix gives the bound with its constants (Theorems D.1 and D.2). Relative to the loss of the zero predictor, the expected loss is at least

$$1 - \frac{1}{P} - \frac{n}{P^2}\exp\Bigl(\frac{2}{P-1}\Bigr)$$

in the classification form, and the same with $P^3$ in place of $P^2$ in the regression form.

## Remarks

- The bound covers networks that stay close to their tangent kernel at a random initialization, because the distribution of this kernel singles out no residue. The source proves that gradient training from independent random weights is itself equivariant (Theorem 3.3, Proposition 4.2), so a network that escapes the bound does so by leaving the fixed kernel, not by breaking the symmetry.
- This wiki's arithmetic with the bound in the classification form: it is about 0.58 for $P = 97$ with 40% of the pairs, the setting of [[lyu2023dichotomy]], and about 0.47 for $P = 61$ with half of the pairs. It is negative, and so empty, for $P = 23$ with 90% of the pairs, the setting of the modular addition run of [[kumar2023grokking]]. These experiments split the pairs without replacement, and the theorem draws them independently.
- A fixed kernel that does not treat all residues alike is outside the theorem and can generalize from a part of the pairs: [[Random block-circulant features let a fixed kernel and a network learn modular arithmetic with little delay]].
- It is a bound on the squared loss, not on the accuracy. The source leaves a bound on the classification error open.
- It says nothing about time. For both explanations it supports one step only: features that are fixed before the data are seen, and that treat all residues alike, do not reach a small squared loss on this task from a small fraction of the points. That a network keeps such features until it has fitted the training set is a separate observation: [[On modular addition the tangent kernel changes mostly after the training set is fitted]].
