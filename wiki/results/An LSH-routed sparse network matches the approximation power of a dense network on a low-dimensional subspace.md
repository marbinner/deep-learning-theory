---
type: result
summary: An LSH-routed sparse network reaches epsilon-uniform error on an L-Lipschitz target with a hash table of size exponential in the subspace dimension but not the ambient one, with a forward pass polynomial in the ambient dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[baykal2022theoretical]]"
locator: "Theorem 4.1"
assumes: ["[[Inputs uniform on a low-dimensional subspace]]"]
uses: ["[[Lipschitz constant]]"]
independent-of: [objective, algorithm, regime]
shows: ["[[Universal approximation property]]"]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Approximation rates]]", "[[Expressivity of mixture of experts]]"]
review: draft
---

Let $f : [-1,1]^d \to \mathbb{R}$ be $L$-Lipschitz and let the inputs be drawn from a distribution that is uniform on a $k$-dimensional subspace of the cube, with $k \ll d$ ([[Inputs uniform on a low-dimensional subspace]]). Then a sparse learner whose routing function hashes the input with locality-sensitive hashing — nearby inputs are more likely to end up in the same hash bucket than far away ones — reaches [[Approximation error (definition)|$\varepsilon$-uniform error]] on $f$ with

$$O\bigl(kL\sqrt{d}^{\,k} \log(L\sqrt{d}/\varepsilon)/\varepsilon^{k}\bigr)$$

samples, using a hash table of size $O(L\sqrt{d}^{\,k}/\varepsilon^{k})$ with probability at least $0.8$, and its forward pass on a new test sample takes $O(dk \log(L\sqrt{d}/\varepsilon))$ time. The table size and the sample count are exponential in the subspace dimension $k$ but the forward-pass time is polynomial in the ambient dimension $d$: the learner adapts to the dimension of the input subspace. The locality of the points hashed to an LSH bucket gives a way to control the approximation error: the hash buckets partition the subspace into sub-regions of small volume, where a constant output approximates the slowly varying target (Section 4 of the source).

```quote
#### Theorem 4.1 .

For any $f:[-1,1]^{d}\to\mathbb{R}$ that is $L$-Lipschitz, and for an input distribution $\mathcal{D}$ that is uniform on a $k$-dimensional subspace in $[-1,1]^{d}$, an LSH-based learner can learn $f$ to $\epsilon$-uniform error with $O(kL\sqrt{d}^{k}\log(L\sqrt{d}/\epsilon)/\epsilon^{k})$ samples using a hash table of size $O(L\sqrt{d}^{k}/\epsilon^{k})$ with probability $\geq 0.8$.
The total time required for a forward pass on a new test sample is $O(dk\log(L\sqrt{d}/\epsilon))$.
```

> [!notation]
> - $\varepsilon$ — the target uniform error of the approximation, as the source's `\epsilon`.

## Proof

The source states the theorem in its Section 4 and defers the proof to the appendix. The routing function is locality-sensitive hashing of the input: the hash buckets partition the subspace into sub-regions of diameter at most $\varepsilon/c$ with at most $(2\sqrt{d}/\varepsilon)^{O(k)}$ non-empty buckets (Lemma 4.2 of the source), and on each bucket the network stores a constant, the representative value of the target there; the [[Lipschitz constant|Lipschitz bound]] makes the error on a bucket at most $L$ times its diameter.

> [!notation]
> - $c$ — the constant of Lemma 4.2 of the source: a constant of the width parameter of the Euclidean LSH family.

## Remarks

- The target is noiseless: the theorem bounds the uniform error on $f$ itself, and no label noise enters. The class of targets is all $L$-Lipschitz functions on the cube, with no smoothness beyond that.
- The bound is worst-case over the class, and the probability $\ge 0.8$ is over the random hash functions.
- The theorem covers one sparse layer: the source's data-dependent sparse model composes to deeper networks, but its theorems are proved for a single sparse layer (Section 2.1 of the source).
- The comparison the source draws is with [[A dense network of random bottom layer needs width exponential in the subspace dimension to learn a Lipschitz target|Theorem 4.3 of the same paper]]: the size and sample complexity of the sparse and the dense model match, but the inference time differs exponentially in $1/\varepsilon$ (Section 4 of the source).
- The source writes the hash model as `\mathsf{LSH}` and the error as `\epsilon`; the statement here writes the error $\varepsilon$, the wiki's spelling.
- [[baykal2022theoretical]]'s Theorem B.1 extends the result to inputs uniform on an unknown $k$-manifold in $[-1,1]^d$ whose transform from a $k$-dimensional subspace has a Jacobian of bounded condition number — a bounded-distortion manifold — and to $1$-Lipschitz targets; the bounds carry over with modified constants: $O(k\sqrt{dk}^{\,k}\log(\sqrt{dk}/\varepsilon)/\varepsilon^{k})$ samples, a hash table of size $O(\sqrt{dk}^{\,k}/\varepsilon^{k})$, and the same $O(dk\log(1/\varepsilon))$ forward-pass time (Theorem B.1 and Appendix B of the source).