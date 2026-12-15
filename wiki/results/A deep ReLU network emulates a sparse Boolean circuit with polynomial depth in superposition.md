---
type: result
summary: "A deep rectified network of width of order the number of circuit inputs to the power two thirds, and depth twice the circuit's depth, emulates any sparse Boolean circuit of polynomial depth entirely in superposition."
rigor: proved
kind: theorem
provenance: published
source: "[[hanni2024mathematical]]"
locator: "Theorem 8, with Lemma 7 in Section 4.2 and Theorem 21 in Appendix D.4"
assumes: ["[[Feature sparsity]]", "[[Universal AND circuit]]", "[[Rectified linear activation]]", "[[Asymptotic in the number of features with polynomial depth]]"]
independent-of: ["initialization", "objective", "algorithm"]
shows: ["[[Computation in superposition (definition)]]"]
quantity: []
uses: []
models: []
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $\mathcal{C}$ be an $s$-sparse [[Boolean circuit]] of width $N$ and [[Circuit depth|depth]] $D = O(N^c)$ for a constant $c$, its inputs being $N$ Boolean features with [[feature sparsity]] $s$. Then there is a feature encoding of the inputs and a [[Rectified linear activation|rectified]] network of width $m = \tilde O(N^{2/3}s^2)$ and depth $2D$ such that the network composed with the encoding [[Linear representation with bounded interference|$\varepsilon$-linearly represents]] every output of $\mathcal{C}$, outside negligible probability, on every input on which $\mathcal{C}$ is $s$-sparse. The width $\tilde O(N^{2/3}s^2)$ is sublinear in the number of features the circuit computes, so the network [[Computation in superposition (definition)|computes the circuit's features in superposition]]: each layer reads the previous layer's features from a superposition and writes its own into one, with an error-correction layer between every two computation layers keeping the error from accumulating with depth.

```quote
Let $\mathcal{C}:\{0,1\}^{m}\rightarrow\{0,1\}^{m}$ be a circuit of width $m$ and of depth $L=O(m^{c})$ polynomial in $m$. There exists a neural network of width $d=\tilde{O}(m^{\frac{2}{3}}s^{2})$ and with depth $2L$ such that ${\mathcal{M}_{w}}(\Phi\boldsymbol{b})$ $\varepsilon$-linearly $\mathcal{C}(\boldsymbol{b})$ for all but a negligible fraction of inputs $\boldsymbol{b}$ on which $\mathcal{C}$ is $s$-sparse.
```

> [!notation]
> - $\mathcal{C}$ — the Boolean circuit the network emulates.
> - $N$ — the number of features, and the width of the circuit that the network emulates.
> - $D$ — the [[Circuit depth|depth]] of the circuit that the network emulates; the network's own depth is $2D$.
> - $c$ — the exponent of the polynomial bound on the circuit's depth, $D = O(N^c)$.
> - $\varepsilon$ — the interference of the read-off of the computed features.
> - $Q$ — the number of features a layer computes, as in [[Computing features in superposition needs a parameter description that grows with the number of features]].

## Proof

In the source, Theorem 8 and Lemma 7 in Section 4.2, with Theorem 21 in Appendix D.4. One layer of the [[universal AND circuit|universal AND construction]] of [[A single-layer ReLU network computes all pairwise ANDs of sparse features in superposition]] emulates one layer of the circuit, reading the previous layer's features from a superposition; an error-correction layer (the paper's Lemma 7, proved as Theorem 21) re-encodes the $s$-sparse Boolean vector it is given, in $m$ dimensions, with the interference divided by a large polylogarithmic constant, which bounds the error that accumulates across the $D$ layers. Alternating the two gives depth $2D$ and width $\tilde O(N^{2/3}s^2)$; the claim holds outside negligible probability in the random choices of the construction.

## Remarks

The paper writes `m` for the number of features and the circuit's width and `d` for the width of the network; this page writes $N$ for the features and $m$ for the width, as in [[Feature sparsity]] and [[A single-layer ReLU network computes all pairwise ANDs of sparse features in superposition]].

The statement in the main body leaves the regularity conditions and the value of $\varepsilon$ implicit, as the paper says it does of the proof sketches in the main body of its Sections 3 and 4; the rigorous statements of the ingredients are Theorem 11 for the emulation of one AND layer, with output interference $\tilde O(s/\sqrt{m})$ when the input interference is bounded, and Theorem 21 for the error-correction layer, which needs the input interference below a polylogarithmic constant $K = K(m)$, polylogarithmic in the width, times $m^{1/4}/(\sqrt{N}\,s^{1/4})$ and brings it to $O(\log(m)\sqrt{s}/\sqrt{m})$, with feature interference $\tilde O(\sqrt{s}/\sqrt{m})$, outside negligible probability. Both ingredients also state a condition on the sparsity, $s = o(\sqrt{N})$ in this page's symbols, which [[Asymptotic in the number of features with polynomial depth]] records.

The theorem is an existence statement about a construction, not a learning result: it says that networks with these weights exist. The paper does show that a randomly initialised one-layer network already represents the single-layer task (its Theorem 3), but not that training finds the deep construction. Its width is polynomial but not almost tight: [[Computing features in superposition needs a parameter description that grows with the number of features]] shows that a network with $m$ neurons computes at most $O(m^2/\log m)$ pairwise conjunctions, and [[adler2024complexity]] constructs one with $O(\sqrt{Q}\log Q)$ neurons for $Q$ conjunctions, against the $\tilde O(N^{2/3}s^2)$ of this theorem.