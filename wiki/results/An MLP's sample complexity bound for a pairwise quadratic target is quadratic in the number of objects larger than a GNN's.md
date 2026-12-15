---
type: result
summary: "For a universe of q objects and the target that sums the squared differences of every pair, the sample complexity bound of an MLP in the setting of Theorem 3.6 is O(q^2) times larger than that of a GNN."
rigor: proved
kind: theorem
provenance: published
source: "[[xu2019whatchan]]"
locator: "Corollary 3.7"
about: ["[[Algorithmic alignment]]"]
architectures: ["[[Graph neural networks]]", "[[Multilayer perceptron]]"]
assumes: ["[[Algorithm stability under perturbed inputs]]", "[[Sequential training with auxiliary labels]]", "[[Learned module functions are Lipschitz]]", "[[Random initialization of an overparameterized two-layer MLP]]", "[[Inputs of unit norm with bounded labels]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Gaussian first layer with a fixed second layer of random signs]]"]
review: draft
---

Suppose the universe $U$ has $q$ objects $Z_1, \ldots, Z_q$ and the target is the sum of the squared differences of every pair, $g(U) = \sum_{i,j} (Z_i - Z_j)^2$. In the setting of [[Better algorithmic alignment improves the sample complexity]], the sample complexity bound for a [[Multilayer perceptron|MLP]] is $O(q^2)$ times larger than the bound for a [[Graph neural networks|GNN]].

```quote
Suppose universe $S$ has $\ell$ objects $X_{1},...,X_{\ell}$, and $g(S)=\sum_{i,j}(X_{i}-X_{j})^{2}$. In the setting of Theorem 3.6, the sample complexity bound for MLP is $O(\ell^{2})$ times larger than for GNN.
```

> [!notation]
> - $q$ — the number of objects in the universe; the source writes it `\ell`, which this wiki uses for the loss.
> - $Z_i$ — the $i$-th object of the universe; the source writes it `X_i`, and this wiki reserves `X` for the matrix of the training inputs.
> - $U$ — the universe: the set of objects one training example is drawn from; the source writes it `S`, and this wiki reserves `S` for the training sample.
> - $g$ — the target: the sum of the squared differences of every pair of objects.

## Proof

The source states the corollary without a proof of its own; Appendix E gives its account. A [[Multilayer perceptron|MLP]] must learn the same pairwise square $(Z_i - Z_j)^2$ for each of the $q^2$ pairs and encode all of them in its weights, so its polynomial has of order $q^2$ terms, and [[Better alignment of an MLP module with a polynomial target grows with its degree|Theorem 3.5 of the source]] turns that into the $O(q^2)$ factor in the sample complexity; a GNN learns the pairwise square once and aggregates the outcomes of the $q^2$ pairs, and the aggregation error $O(q^2 \varepsilon)$ it incurs is the same for both architectures, so it cancels in the comparison (Appendix E).

## Remarks

- The corollary compares the sample complexity bounds of two architectures on one target through their alignment, not measured sample complexities; the experiments of the source compare test accuracies at fixed training-set sizes.
- The corollary is about a pairwise quadratic target, which the source introduces as one of the "simple relations" on which the GNN aligns better than the MLP (Section 3.2); it says nothing about targets outside it.
- The $O(q^2)$ factor is the gap between the two bounds, and the source reads it as the reason a GNN needs fewer samples than an MLP for relational tasks ([[xu2019whatchan]], Section 3.2).
- The MLP side of the comparison leans on Theorem 3.5, which is stated for an "overparameterized and randomly initialized two-layer MLP" ([[Random initialization of an overparameterized two-layer MLP]]) and, as its Appendix C says, generalizes Theorem 6.1 of [[arora2019fine]] and refers there for the complete list of assumptions: i.i.d. data with unit-norm inputs and labels of absolute value at most one ([[Inputs of unit norm with bounded labels]]), the quadratic [[Squared loss]], and gradient descent on the first layer with the output layer fixed ([[Gradient descent (definition)]], [[Gaussian first layer with a fixed second layer of random signs]]). The corollary records those inherited conditions too, since it inherits the bound. The GNN side is the bound of Theorem 3.6, which holds for any learning algorithm under its three assumptions.
