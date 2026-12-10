---
type: result
summary: A one-layer ReLU network whose width grows as the square root of the number of features computes every pairwise AND of sparse Boolean features, with the inputs in superposition, up to any accuracy.
rigor: proved
kind: theorem
provenance: published
source: "[[hanni2024mathematical]]"
locator: "Theorem 2"
assumes: ["[[Feature sparsity]]", "[[Universal AND circuit]]", "[[Rectified linear activation]]"]
independent-of: ["initialization", "objective", "algorithm"]
shows: ["[[Computation in superposition (definition)]]"]
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let the input be $N$ Boolean features with [[feature sparsity]] $s$, and let the target be the [[universal AND circuit]] on them. Fix the sparsity limit $s$ and an accuracy $\varepsilon < 1$. Then there is a feature embedding $E$, as in [[Superposition (definition)]], and a [[Rectified linear activation|rectified]] network with one hidden layer of width $m = \tilde O(\sqrt{N}/\varepsilon^2)$, such that the network composed with $E$ computes each of the $\binom{N}{2}$ pairwise conjunctions with [[linear representation with bounded interference|interference]] at most $\varepsilon$, on every $s$-sparse input. The columns of $E$ are almost orthogonal unit vectors, so the input features are themselves in superposition. The width is far below the number $\binom{N}{2}$ of features that the layer computes, so the network [[Computation in superposition (definition)|computes them in superposition]].

```quote
Let $s\in\mathbb{N}$ be a fixed sparsity limit and $\varepsilon<1$ a fixed interference parameter.
There exists a feature encoding $\Phi$ and single-layer neural net ${\mathcal{M}_{w}}(x)=\mathrm{MLP}(x)=\mathrm{ReLU}({W_{\textrm{in}}}x+{w_{\textrm{bias}}})$ with input size and width $d=\tilde{O}(\sqrt{m}/\varepsilon^{2})$, where ${\mathcal{M}_{w}}\circ\Phi$ $\varepsilon$-linearly represents $\mathcal{C}_{\mathrm{UAND}}$ on all $s$-sparse inputs $\boldsymbol{b}$.
```

## Proof

In the source, by construction. Every neuron has input weight one on a random subset of the features and weight zero on the rest, and bias minus one, so it is active when at least two features of its subset are. The subsets are drawn so that each feature is read by $\Theta(\log^2 N \sqrt{m})$ neurons and each pair by $\Theta(\log^4 N)$ of them. The conjunction of two features is read off by averaging the neurons that read both of them, and the features that are active besides the pair contribute an error of order $\log^4 N/\sqrt{m}$, which the stated width brings below $\varepsilon$ (Section 3.2 and Appendix D). The same construction with $E$ the identity proves the case of inputs that are not in superposition.

## Remarks

The paper writes `m` for the number of features and `d` for the width; this page writes $N$ for the number of features and $m$ for the width. Its `Φ` is the embedding $E$ here.

The theorem is an existence statement about weights: it says that a network with such weights computes the conjunctions, and not that training finds them. The paper also proves that a randomly initialised network of width $\tilde\Omega(1/\varepsilon^2)$ already represents them on $s$-sparse inputs, without training, outside negligible probability (its Theorem 3), and it does not show that gradient descent on this task finds the construction.

The bound on the width is what makes this computation in superposition: the network computes $\binom{N}{2}$ features with of order $\sqrt N$ neurons. [[Computing features in superposition needs a parameter description that grows with the number of features]] shows that in the parameter-driven model with square weight matrices a network of $m$ neurons computes at most $O(m^2/\log m)$ features.
