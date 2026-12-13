---
type: result
summary: At a fixed width, the product of the layers of a linear residual network with independent standard Gaussian weights, divided by its norm, converges almost surely to rank one as the depth grows, and so do the representations of any inputs.
rigor: proved
kind: lemma
provenance: published
source: "[[daneshmand2020batch]]"
locator: "Lemma 3(a) and Appendix F"
assumes: ["[[Deep linear network (definition)]]", "[[Linear residual layers with a fixed branch scale below one]]", "[[Independent standard Gaussian entries of the weight matrices]]", "[[Depth tending to infinity at a fixed width]]"]
independent-of: [data, target, objective, algorithm]
supports: ["[[Deeper networks map more parameter volume to low-rank embeddings]]"]
models: ["[[Deep linear network]]"]
about: ["[[Low-rank bias]]"]
review: draft
---

Take a [[Deep linear network (definition)|deep linear network]] of fixed width $m$ whose layers are [[Linear residual layers with a fixed branch scale below one|residual, $I + \gamma W^{(l)}$ with a fixed $\gamma \in (0, 1)$]], and whose weight matrices have [[Independent standard Gaussian entries of the weight matrices|independent standard Gaussian entries]]. Let $P_L$ be the product of its first $L$ layers, as in that condition. As the [[Depth tending to infinity at a fixed width|depth grows at fixed width]], almost surely every limit point of $P_L / \lVert P_L \rVert$ is a matrix of rank one. The representations $P_L x / \lVert P_L \rVert$ of any fixed set of inputs then approach vectors that all lie on one line.

```quote
Suppose that $\gamma\in(0,1)$ and assume the weights $W_{\ell}$ to be initialized as in Def. 1 with element-wise distribution ${\mathcal{P}}$. Then we have for linear networks, which follow recursion (6), that: [...] If ${\mathcal{P}}$ is standard Gaussian, then the sequence $\{\widetilde{H}_{\ell}\}$ converges to a rank one matrix.
```

## Proof

The source applies a theorem on products of independent random matrices (its Lemma 18, Theorem 3.1 of Bougerol's book on products of random matrices). If the support of the law of the factors is strongly irreducible, so that no finite union of proper subspaces is mapped into itself by all of them, and contracting, so that it contains a sequence whose normalized versions converge to rank one, then almost surely every limit point of the normalized product has rank one. With Gaussian entries, the factor $I + \gamma W^{(l)}$ has a density on all $m \times m$ matrices, so its support is every matrix. That support contains the powers of $I + \gamma e_1 e_1^\top$, which become rank one when normalized, and the images of any non-zero vector under its matrices fill the whole space, which no finite union of proper subspaces does.

> [!notation]
> - $e_1$ — the first vector of the standard basis.

## Remarks

- The source writes the width as `d`, the depth as `ℓ` and the normalized representations as `H̃_ℓ = B_ℓ X / ‖B_ℓ‖`. Its statement says that they converge to a rank-one matrix. The proof shows that all limit points have rank one, which is what this note states.
- The same theorem covers plain products of Gaussian matrices, without the identity. The source recalls that for them the gap between the largest singular value and the next grows exponentially with the number of factors, as their Lyapunov exponents describe, so that the normalized product converges to rank one.
- How this bears on [[Deeper networks map more parameter volume to low-rank embeddings]], in this wiki's reading: the unit sphere of matrices is compact, so "every limit point has rank one" means that the distance from $P_L / \lVert P_L \rVert$ to the matrices of rank one tends to zero almost surely, hence in probability. So for every tolerance, the share of the Gaussian parameter space whose normalized embedding is within that tolerance of rank one tends to one as the depth grows. That is the conjecture's claim at initialization, in the limit of depth at fixed width. It complements [[The effective rank of a product of random Gaussian matrices decreases with the number of factors]], which is in the limit of width at fixed depth. It does not show that the share grows with every added layer, and it is about linear networks only.
- With batch normalization after each layer the collapse does not happen: the source proves that the rank of the representations, averaged over the layers, stays at least of order $\sqrt{m}$ (its Theorem 2).
