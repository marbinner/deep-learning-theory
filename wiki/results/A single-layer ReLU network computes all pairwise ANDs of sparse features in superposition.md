---
type: result
summary: A one-layer ReLU network of width growing as the square root of the number of features divided by the square of the accuracy computes every pairwise AND of sparse Boolean features, with the inputs in superposition, up to any fixed accuracy.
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

Let the input be $N$ Boolean features with [[feature sparsity]] $s$, and let the target be the [[universal AND circuit]] on them. Fix the sparsity limit $s$ and an accuracy $\varepsilon < 1$. Then there is a feature embedding $E$, as in [[Superposition (definition)]], and a [[Rectified linear activation|rectified]] network with one hidden layer of width $m = \tilde O(\sqrt{N}/\varepsilon^2)$, such that the network composed with $E$ computes each of the $\binom{N}{2}$ pairwise conjunctions with [[linear representation with bounded interference|interference]] below $\varepsilon$, on every $s$-sparse input. The columns of $E$ are almost orthogonal unit vectors, so the input features are themselves in superposition. For $N$ large enough that the count $\binom{N}{2}$ passes the bound $\tilde O(\sqrt{N}/\varepsilon^2)$ — at $\varepsilon = 0.05$ already for every $N \ge 87$ — the width is far below the number of features the layer computes, so the network [[Computation in superposition (definition)|computes them in superposition]].

```quote
Let $s\in\mathbb{N}$ be a fixed sparsity limit and $\varepsilon<1$ a fixed interference parameter.
There exists a feature encoding $\Phi$ and single-layer neural net ${\mathcal{M}_{w}}(x)=\mathrm{MLP}(x)=\mathrm{ReLU}({W_{\textrm{in}}}x+{w_{\textrm{bias}}})$ with input size and width $d=\tilde{O}(\sqrt{m}/\varepsilon^{2})$, where ${\mathcal{M}_{w}}\circ\Phi$ $\varepsilon$-linearly represents $\mathcal{C}_{\mathrm{UAND}}$ on all $s$-sparse inputs $\boldsymbol{b}$.
```

```figure
id: relu-width-sqrt-features
title: The width of the layer against the number of features it computes
about: The growth of the width $m = \tilde O(\sqrt{N}/\varepsilon^2)$ that Theorem 2 of Hänni, Mendel, Vaintrob and Chan, "Mathematical Models of Computation in Superposition" (2024), arXiv:2408.05451, gives for a one-layer rectified network that computes every pairwise AND of $N$ sparse features, against the number $\binom{N}{2}$ of conjunctions that Definition 4 of the circuit counts. The curve draws the bound with its polylogarithmic factors and constants dropped, $\sqrt{N}/\varepsilon^2$, over any $N$ from 2 to 1024 on logarithmic axes, to show the growth rates: the paper gives the bound only asymptotically, in $m$ large and with the hidden factors chosen suitably, and does not state a width at a given $N$. The grey curve is the count $N(N-1)/2$. At the default $\varepsilon = 0.05$ the drawn width rises from 566 at $N = 2$ to 12800 at $N = 1024$ and the count from 1 to 523776, so beyond about $N = 87$ the layer computes more features than it has neurons; those numbers are what the drawn formula gives, not the paper's.
x: number of features *N* | 2 .. 1024 | log
y: width *m* and conjunctions computed | 0.5 .. 1000000 | log
control: eps | interference *ε* | 0.01 .. 0.5 step 0.01 | 0.05
series: width of the layer *m* | sqrt(x) / eps^2
series: conjunctions computed | sum(j, 1, floor(x) - 1, x - j) | grey
```

## Proof

In the source, by construction. Every neuron has input weight one on a random subset of the features and weight zero on the rest, and bias minus one, so it is active when at least two features of its subset are. The subsets are drawn so that each feature is read by $\Theta(\log^2 N \sqrt{m})$ neurons in expectation and each pair by $\Theta(\log^4 N)$ in expectation. The conjunction of two features is read off by averaging the neurons that read both of them. The source derives its error bound only for Theorem 1: in Theorem 1 the features active besides the pair contribute an error of at most $O(\log^4 N/\sqrt{m})$, which that theorem's width $d = \Theta(\log^8 N/\varepsilon^2)$ brings below $\varepsilon$ outside negligible probability (Section 3.1 and Appendix D), and Theorem 2 reuses those neurons through the encoding $E$, its sketch ending only with the statement that tracking the error terms needs $d = \tilde\Theta(\sqrt{N})$ neurons (Section 3.2). The case of inputs that are not in superposition is a separate theorem, Theorem 1, with width polylogarithmic in $N$.

## Remarks

> [!notation]
> - $\delta$ — the scale of the normal distribution from which the input weights of the MLP of Theorem 3 of the source are drawn.

The paper writes `m` for the number of features and `d` for the width; this page writes $N$ for the number of features and $m$ for the width. Its `Φ` is the embedding $E$ here.

The theorem is an existence statement about weights: it says that a network with such weights computes the conjunctions, and not that training finds them. The paper does not state anything about gradient descent on this task. The paper also proves (its Theorem 3) that a one-layer MLP of width $\tilde\Omega(1/\varepsilon^2)$ whose input weights are i.i.d. from a normal distribution with mean zero and variance $\delta^2$ and whose bias is zero $\varepsilon$-linearly represents the universal AND circuit on $s$-sparse inputs, outside negligible probability.

The bound on the width is what makes this computation in superposition: the network computes $\binom{N}{2}$ features with of order $\sqrt N$ neurons, once $N$ is large enough that the count passes the bound. [[Computing features in superposition needs a parameter description that grows with the number of features]] shows that in the parameter-driven model with square weight matrices a network of $m$ neurons computes at most $O(m^2/\log m)$ features.
