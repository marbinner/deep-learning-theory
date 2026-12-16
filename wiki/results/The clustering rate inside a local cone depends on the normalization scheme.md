---
type: result
summary: "Inside a narrow cone, the variance of token directions decays with a rate proportional to the variance itself for Post-LN, to the variance over time for Pre-LN, Peri-LN and Mix-LN, and to the variance over sqrt(t) for sqrt-scaling."
rigor: proved
kind: theorem
provenance: published
source: "[[karagodin2025normalization]]"
locator: "Theorem 4.3"
assumes: ["[[Normalized attention dynamics]]", "[[Identity value matrix with bounded query-key product]]", "[[Tokens initialized in a local cone]]"]
shows: ["[[Token clustering]]"]
independent-of: [target, objective, algorithm, regime]
architectures: ["[[Transformers]]"]
about: ["[[Token dynamics as interacting particles]]"]
review: draft
---

Consider the [[Normalized attention dynamics|normalized attention dynamics]] with $V = I_d$ and arbitrary query and key matrices $Q$ and $C$ satisfying $\lVert Q^\top C \rVert \le 1$, initialized in a [[Tokens initialized in a local cone|local cone]] with width parameter $\delta$. Let

$$\bar z(t) = \frac{1}{N}\sum_{j=1}^{N} z_j(t), \qquad \nu(t) = \frac{1}{N}\sum_{j=1}^{N}\lVert z_j(t) - \bar z(t) \rVert^{2}.$$

Then:

- for Pre-LN and Peri-LN, every radius grows at least linearly, $r_k(t) \ge (1-\delta)t$;
- the variance proxy decays at the following order:

$$\frac{\mathrm{d}}{\mathrm{d}t}\nu(t) \asymp \begin{cases} -\nu(t), & \text{Post-LN}, \\ -\nu(t)/t, & \text{Pre-LN, Peri-LN and Mix-LN}, \\ -\nu(t)/\alpha_t, & \text{nGPT}, \\ -\nu(t)/\sqrt{t}, & \text{sqrt-scaling}. \end{cases}$$

Post-LN therefore contracts exponentially at late times while Pre-LN, Peri-LN and Mix-LN contract polynomially, as an inverse power of $t$, and sqrt-scaling contracts faster than polynomial but slower than exponential.

> [!notation]
> - $\bar z(t)$ — the average of the token directions at time $t$.
> - $\nu(t)$ — the variance proxy of the token directions at time $t$, the mean squared distance from their average.

```quote
#### Theorem 4.3 .

Consider the normalized attention dynamics with $V=I_{d}$ and arbitrary $Q,K$ s.t. $\|Q^{\top}K\|\leq 1$, initialized at $\theta_{1}(0),\ldots,\theta_{n}(0)$ in a local cone, namely $\langle\theta_{j}(0),\theta_{k}(0)\rangle\geq 1-\delta$ for $\delta<1/(100n^{2}\beta^{2})$. Let the cluster center be defined as $\bar{\theta}=\frac{1}{n}\sum_{j=1}^{n}\theta_{j}$. Then the following properties hold

- (i)

Radial growth For all $k$, the radial component satisfies

$$r_{k}(t)\geq(1-\delta)t,\quad\text{for both {Pre-LN}{} and {Peri-LN}{}}$$

- (ii)

Speed of clustering. It holds

$$\frac{d}{dt}\mathrm{Var}(t)=\left\{\begin{array}[]{ll}-\Theta(\mathrm{Var}(t)),&\quad\text{for {Post-LN}{}}\\
-\Theta\left(\mathrm{Var}(t)/t\right)&\quad\text{for {Pre-LN}{}}\\
-\Theta\left(\mathrm{Var}(t)/t\right)&\quad\text{for {Peri-LN}{}}\\
-\Theta\left(\mathrm{Var}(t)/\alpha_{t}\right)&\quad\text{for {nGPT}{}}\\
-\Theta\left(\mathrm{Var}(t)/t\right)&\quad\text{for {Mix-LN}{}}\\
-\Theta\left(\mathrm{Var}(t)/\sqrt{t}\right)&\quad\text{for {sqrt-scaling}{}}\\
\end{array}\right.$$
```

## Remarks

- The theorem extends the symmetric orthogonal comparison to a local cone of directions with arbitrary bounded query-key product and identity value matrix; it is the source's general local rate statement ([[karagodin2025normalization]]).
- The source uses the decay of this variance proxy as a proxy for how fast tokens collapse to a point, and notes that the intermediate regime outside the initial and terminal speeds remains uncharacterized ([[karagodin2025normalization]]).
