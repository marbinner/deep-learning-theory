---
type: result
summary: Deep ReLU networks of width d 3^{d+3}, depth L and parameter bound 2^{C_4 L} approximate every target in the unit ball of an L2 Sobolev space of order s to error of order p^{-2s/d}.
rigor: proved
kind: theorem
provenance: published
source: "[[mao2026neural]]"
locator: "Theorem 10"
assumes: ["[[Target in the unit ball of an L2 Sobolev space]]", "[[Rectified linear activation]]"]
independent-of: [data, initialization, objective, algorithm, regime]
quantity: ["[[Approximation error (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Depth separation with bounded precision]]"]
review: draft
---

Let $s\ge1$ and $d\ge1$ be the order and dimension fixed by the [[Target in the unit ball of an L2 Sobolev space|target assumption]], let $m=d3^{d+3}$ be the width, let $L\ge29+d3^{d+3}$ be the depth, and let $P=2^{C_{4}L}$ for a constant $C_{4}=C_{4}(d)$. There is a map sending every target $f^\star$ in the unit ball of $\mathcal{W}^{s,2}([0,1]^{d})$ to a depth-$L$, width-$m$ [[Rectified linear activation|ReLU]] network whose parameters are bounded by $P$ and whose $L^{2}([0,1]^{d})$ error satisfies

$$\sup_{f^\star}\lVert T(f^\star)-f^\star\rVert_{L^{2}([0,1]^{d})}\lesssim p^{-2s/d},$$

where $p$ is the total number of parameters and the constant is absolute for fixed $d$.

```quote
Let $W=d3^{d+3}$, $n\geq 29+d3^{d+3}$, $M=2^{C_{4}n}$ for some constant $C_{4}=C_{4}(d)$, and $\Omega=[0,1]^{d}$, then the function $$T_{n}(f)=\arg\min\limits_{g\in\Sigma_{W,n}(M)}\|f-g\|_{L^{2}(\Omega)}$$ satisfies $$\sup\limits_{f\in\mathbb{B}(\mathcal{H}^{r}(\Omega))}\left\|T_{n}(f)-f\right\|_{L^{2}(\Omega)}\lesssim N^{-\frac{2r}{d}},\quad f\in\mathbb{B}(\mathcal{H}^{r}(\Omega)),$$ (4.17) where $N$ is the total number of parameters.
```

> [!notation]
> - $C_{4}$ — the constant depending on the dimension in the parameter bound.
> - $P$ — the bound on the magnitude of every parameter of the network.
> - $T$ — the map from a target to the approximating network's function.

## Proof

Theorem 10 of [[mao2026neural]], quoted from an earlier result the paper cites: the estimator $T_{L}$ minimizes the $L^{2}$ error over a fixed deep ReLU architecture with width $d3^{d+3}$, depth $L$ and parameters bounded by $P=2^{C_{4}L}$, and its worst-case error over the Sobolev unit ball is of order $p^{-2s/d}$.

## Remarks

- The rate $p^{-2s/d}$ is the superconvergence rate of deep ReLU networks in terms of the number of parameters; the source contrasts it with the classical rate $p^{-s/d}$.
- The parameters are real numbers bounded by $P$, which grows exponentially with depth; the result is a parameter-rate statement and does not itself bound the number of bits needed to store them. The bit-based statement is [[Binary encoding of deep ReLU networks gives a bit rate Nbits to the minus 2s over 3d]].
