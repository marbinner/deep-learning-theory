---
type: result
summary: At the optimum of the skip-gram with negative sampling objective, the inner product of a word vector and a context vector equals their pointwise mutual information minus the logarithm of the number of negative samples.
rigor: proved
kind: theorem
provenance: published
source: "[[Levy and Goldberg (2014)]]"
locator: "Section 3.1, Equations (6) and (7)"
assumes: ["[[Word-context co-occurrence data]]", "[[Skip-gram with negative sampling objective]]", "[[Embedding dimension at least the rank of the shifted pointwise mutual information matrix]]"]
quantity: "[[Shifted pointwise mutual information matrix]]"
about: "[[Word embeddings as matrix factorization]]"
independent-of: [target, initialization, algorithm]
review: draft
---

Let the corpus be [[Word-context co-occurrence data]] with counts $n_{az}$, $n_a$, $n_z$ and $n$, and let the objective be [[Skip-gram with negative sampling objective]] with $\kappa$ negative samples, in an embedding dimension at least the rank of the [[Shifted pointwise mutual information matrix]]. Then every word-context pair can be set independently, and at the maximum of the objective

$$u_a^\top v_z = \mathrm{PMI}(a,z) - \log \kappa$$

for every pair $(a,z)$ whose count is positive. The matrix that the objective is factorizing is therefore the shifted pointwise mutual information matrix, and the factorization is exact when the dimension allows it.

```quote
To optimize the objective, we define $x = \vec w \cdot \vec c$ and find its partial derivative with respect to $x$: [...] We compare the derivative to zero, and after some simplification, arrive at: [...] Interestingly, the expression $\log\left(\frac{\#(w,c)\cdot|D|}{\#(w)\cdot\#(c)}\right)$ is the well-known pointwise mutual information (PMI) of $(w,c)$, which we discuss in depth below. Finally, we can describe the matrix $M$ that SGNS is factorizing: [...] $M^{\mathrm{SGNS}}_{ij} = W_i \cdot C_j = \vec w_i \cdot \vec c_j = \mathrm{PMI}(w_i,c_j) - \log k$
```

## Proof

The source derives the value of each inner product from the objective, in four steps (Section 3.1). First, the expectation over negative contexts is written out, so that the objective of one pair $(a,z)$ becomes

$$\mathcal{J}(a,z) = n_{az} \log \varsigma(u_a^\top v_z) + \kappa \, \frac{n_a \, n_z}{n} \log \varsigma(-u_a^\top v_z) ,$$

which is the pair's own term of the global objective once the counts are collected. Second, with $x = u_a^\top v_z$, the derivative of that term with respect to $x$ is $n_{az} \varsigma(-x) - \kappa \, n_a n_z \varsigma(x) / n$. Third, setting it to zero gives a quadratic equation in $\mathrm{e}^{x}$, whose only admissible root is

$$\mathrm{e}^{x} = \frac{n_{az} \, n}{\kappa \, n_a \, n_z} .$$

Fourth, taking logarithms gives $u_a^\top v_z = \log(n_{az} n / (n_a n_z)) - \log \kappa$, which is the pointwise mutual information of the pair minus $\log \kappa$. The embedding dimension enters only through the assumption that the pairs can be optimized independently: without it, the products must share dimensions and cannot all take these values.

## Remarks

- The source states the result for the matrix of inner products, not for the vectors separately: the optimum fixes $u_a^\top v_z$ (Section 3.1).
- The result is about the optimum of the objective. The source is explicit that it does not prove that the stochastic gradient updates used in practice reach it, and says it is not aware of a formal proof that the method maximizes the dot product of similar words (Section 2). The algorithm is therefore not part of the statement.
- A word-context pair that never occurs has count zero and pointwise mutual information minus infinity, so the statement is about the pairs with positive count. The source handles the unobserved pairs by taking the positive part of the matrix, which is a different matrix and a different statement (Section 3.3).
- The same derivation applied to noise-contrastive estimation gives the shifted log conditional probability of a word given its context, $\log(n_{az}/n_z) - \log \kappa$, which the source states as Equation (8).
- The source writes the word vector as `w`, the context vector as `c` and the embedding dimension as `d`; this page writes $u_a$, $v_z$ and $r$, and $n_{az}$, $n_a$, $n_z$, $n$ for the counts it writes as `#(w,c)`, `#(w)`, `#(c)` and `|D|`.
