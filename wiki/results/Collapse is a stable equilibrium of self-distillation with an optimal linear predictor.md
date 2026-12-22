---
type: result
summary: With a stopped gradient and an exact ridge-optimal linear predictor, the zero representation is a stable equilibrium at every penalty, and so are representations that hold only some of the leading canonical directions.
rigor: proved
kind: proposition
provenance: published
source: "[[arbel2026peira]]"
locator: "Proposition 4.2; proof in Appendices B.5, C.2.2 and F"
assumes: ["[[Two views with an integrable density ratio]]", "[[Distinct canonical correlations of two views]]", "[[Square-integrable encoders with a linear predictor]]", "[[Ridge-regularized symmetric prediction loss]]", "[[Self-distillation flow with an optimal linear predictor]]"]
independent-of: [target, initialization, regime]
uses: ["[[Self-distillation with an optimal linear predictor has a Lyapunov function and converges from every start]]"]
proof-uses: ["[[Coordinates of two encoders in the canonical directions of their views]]"]
shows: ["[[Representational collapse]]", "[[Dimensional collapse]]"]
explains: ["[[Dimensional collapse]]"]
about: ["[[Non-contrastive self-supervised learning]]", "[[Asymmetry between teacher and student]]", "[[Partial collapse in self-supervised learning]]"]
review: draft
---

Take the setting in which [[Self-distillation with an optimal linear predictor has a Lyapunov function and converges from every start|self-distillation with an optimal linear predictor converges from every start]]: arbitrary square-integrable encoders with values in $\mathbb{R}^m$, two views with distinct canonical correlations $c_1 > c_2 > \dots$ and an integrable density ratio, and penalty $\lambda > 0$. Call an equilibrium *stable* if the flow linearized at it has no growing direction. The stable equilibria are exactly

$$U(x_1) = \frac{1}{\sqrt2} \Bigl[ \sum_{i \le r_+} h_+(c_i)\, u_i(x_1)\, q_{i,+} + \sum_{i \le r_-} h_+(c_i)\, u_i(x_1)\, q_{i,-} \Bigr], \quad V(x_2) = \frac{1}{\sqrt2} \Bigl[ \sum_{i \le r_+} h_+(c_i)\, v_i(x_2)\, q_{i,+} - \sum_{i \le r_-} h_+(c_i)\, v_i(x_2)\, q_{i,-} \Bigr],$$

with $h_+(c) = \frac12 \bigl( c + \sqrt{c^2 - 4\lambda} \bigr)$, orthonormal vectors $q_{i,\pm}$, and any numbers $r_+, r_- \ge 0$ with $r_+ + r_- \le m$ such that $c_i \ge 2\sqrt\lambda$ for every direction that is used. So a stable equilibrium holds leading directions without gaps, each with the larger of its two possible sizes.

Two consequences are about collapse.

- **Total collapse is stable.** The choice $r_+ = r_- = 0$ is allowed for every $\lambda > 0$: the representation $U = V = 0$ attracts all encoders that start near it.
- **Partial collapse is stable.** Let $r_\star$ be the largest $i \le m$ with $c_i \ge 2\sqrt\lambda$. Equilibria with $r_+$ and $r_-$ both below $r_\star$ are stable, although they hold fewer different directions than the penalty and the embedding dimension allow. Those with $r_+ = r_\star$ or $r_- = r_\star$ hold as many as possible, and they are stable too.

```quote
Proposition 4.2 shows that collapse is not ruled out by the self-distillation dynamics: the trivial equilibrium is stable, and so are certain low-rank equilibria. Non-collapsed solutions are stable equilibria spanning the largest possible number of independent canonical directions. [...] are partially collapsed, as they do not span a maximal CCA subspace.
```

> [!notation]
> - $r_+$, $r_-$ — the numbers of leading directions that a stable equilibrium holds with the two embeddings agreeing, and with the two embeddings opposite.
> - $q_{i,\pm}$ — the unit vector of the embedding space that carries the direction $i$ with that sign.
> - $r_\star$ — the largest number of canonical directions that a stable equilibrium with one sign can hold.
> - $h$ — the size of a canonical direction in the encoders: the factor in front of $u_i(x_1)/\sqrt2$ and $v_i(x_2)/\sqrt2$.

```figure
id: jepa-canonical-direction-size
title: Size of a canonical direction at equilibrium against its canonical correlation *c*
about: The formulas of Propositions 4.1 to 4.4 of the source for one canonical direction. For self-distillation with an optimal linear predictor the size is (c + √(c² − 4λ))/2 at a stable equilibrium and (c − √(c² − 4λ))/2 at an unstable one, for c at or above 2√λ. Zero is stable at every c. For the gradient flow of the PEIRA objective the size at a stable equilibrium is √(√c − λ), and it falls to zero continuously at c = λ². Drawn for c from 0 to 1.
x: canonical correlation *c* | 0 .. 1
y: size of the direction | 0 .. 1
control: lam | penalty *λ* | 0.01 .. 0.3 step 0.01 | 0.1
let: d = x^2 - 4*lam
series: self-distillation, stable | if(d >= 0, (x + sqrt(d))/2, nan)
series: PEIRA, stable | if(sqrt(x) > lam, sqrt(sqrt(x) - lam), 0)
series: self-distillation, unstable | if(d >= 0, (x - sqrt(d))/2, nan) | grey
rule: x = 2*sqrt(lam) | *c* = 2√*λ*
```

## Proof

Appendix F of the source. In [[Coordinates of two encoders in the canonical directions of their views|canonical coordinates]] the linearized flow has an explicit eigenbasis at every equilibrium (Proposition B.7). At zero, every direction decays at the rate $\lambda$. At an equilibrium with $r \ge 1$ directions there are two kinds of growing direction, and either one makes the equilibrium unstable (Proposition B.9). A direction that has the smaller size $h_-$ moves away from it. And a direction that is used while a better correlated one of the same sign is missing gives way to the missing one. If neither occurs, no eigenvalue has the growing sign.

> [!notation]
> - $r$ — the number of directions that the equilibrium holds.

## Remarks

- **Where the barrier comes from.** Let the encoders hold one direction only, with canonical correlation $c$ and size $h$. The equations of the source then reduce to $\mathrm{d}h/\mathrm{d}t = -\lambda h \bigl( 1 - c^2 h^2 / (h^2 + \lambda)^2 \bigr)$. The size grows only while $h_-(c) < h < h_+(c)$, where $h_-(c) = \frac12 \bigl( c - \sqrt{c^2 - 4\lambda} \bigr)$. Below $h_-(c)$, which is close to $\lambda / c$ when $\lambda$ is small, it decays to zero. An embedding that starts small predicts little, so its predictor is small, and then the gradient that would make it grow is weaker than the penalty. This is the grey curve of the figure.
- **The linear model has the same barrier.** [[tian2021dynamics]] analyses the [[Linear self-supervised model with a predictor]] with a trained, symmetric predictor, isotropic data and augmentation, and a target proportional to the online network. Once the predictor and the correlation of its inputs share their eigenvectors, each mode follows an equation of its own. With weight decay, and for a fixed ratio of the target to the online network, zero is stable in it, an unstable point separates zero from a larger stable one, and above a threshold of the weight decay only zero is left (its Section 3.2). The result here needs none of these conditions on the encoders and the data, but it takes the predictor to be exact.
- **The start decides.** The source trains two linear encoders on Gaussian views with a known answer of four directions, with an exact predictor. From Gaussian weights of standard deviation $10^{-2}$ or $10^{-3}$ it recovers four directions, from $10^{-4}$ three, from $10^{-5}$ one and from $10^{-6}$ none within 400,000 steps. The [[PEIRA objective]] recovers all four from every one of these starts (Appendix G.11, Figure G.6).
- **A large penalty leaves only collapse.** Correlations are at most $1$, so for $\lambda > 1/4$ zero is the only equilibrium.
- **One direction can also be collapse.** The first canonical direction is the constant function, because the second moments are not centred. For $\lambda \le 1/4$ the equilibrium with $r_+ = 1$ and $r_- = 0$ is stable, and it gives every input the same vector.
- The theorem is about the linearized flow, and it counts a direction that neither grows nor decays as stable. For $m \ge 2$ there are always such directions at a nonzero equilibrium, because rotating the embedding space changes nothing. The theorem does not say how large the set of starts is that ends in each equilibrium.
- It does not contradict [[Removing the stop-gradient collapses the linear self-supervised model]] or [[Removing the predictor collapses the linear self-supervised model]]. Those say that without either ingredient the weights decay to zero. This one says that with both of them zero is still an attractor, and that others exist beside it.
- The setting has no moving-average target. The source leaves its stability open (footnote 2).
