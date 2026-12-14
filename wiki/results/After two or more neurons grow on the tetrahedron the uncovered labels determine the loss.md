---
type: result
summary: Once each large neuron has a different peak and the previous loss floor has been crossed, the uncovered vertices account for the entire limiting loss on the next interval.
rigor: proved
kind: lemma
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Successive growth times on tetrahedral inputs]]"]
uses: ["[[Successive growth times on tetrahedral inputs]]", "[[The first neuron on the tetrahedron leaves a nonzero residual]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use the [[Tetrahedral inputs with unit labels|tetrahedron]] and a fixed finite width. Train both layers of the bias-free network by [[Gradient flow (definition)|gradient flow]] from $\varepsilon\xi_j$ per neuron, with $\xi_j$ fixed and $\varepsilon\to0$. Use

$$f(x)=\sum_j a_j\varphi(w_j^\top x),\qquad \varphi(z)=z^2\tanh z,\qquad
r_i=1-f(x_i),\qquad \mathcal L=\frac18\sum_i r_i^2.$$

Select $h\in\{2,3,4\}$ active neurons and assign them distinct vertices. Use the [[Successive growth times on tetrahedral inputs|loss levels]] $D_h=(4-h)/8$ for these $h$, with $D_1=49/122$. Suppose the following conditions hold on intervals of bounded scaled duration.

- At entry $\varepsilon\lVert\theta\rVert\to0$ and $\mathcal L\le D_{h-1}-\delta$ for fixed $\delta>0$.
- All other neurons have norm $O(\varepsilon)$. The active ones, oriented to have $a_j>0$, have positive assigned projections $z_j$ and all other projections at most $M\varepsilon^3$ for fixed $M$. They satisfy $a_j\ge\lVert w_j\rVert/2$.
- The negative part of the residual is uniformly $o(1)$.

Then $\varepsilon\sup_t\lVert\theta(t)\rVert\to0$ throughout these intervals. Each active neuron's assigned prediction stays bounded below by a positive constant. At any positive scaled distance from entry, uniformly to the end, $\mathcal L\to D_h$, and $r$ tends to zero on the covered vertices and one elsewhere.

> [!notation]
> - $\varepsilon$ — the positive scale multiplying the starting parameters.
> - $\xi_j$ — fixed starting vector of neuron $j$ before scaling.
> - $a_j$ — output weight of neuron $j$, with $a$ for a single neuron.
> - $r$ — actual label residual vector along the full flow.
> - $z$ — activation argument or projection on the assigned vertex.
> - $h$ — number of active neurons.
> - $D_h$ — loss level prescribed after $h$ arrivals.
> - $\delta$ — fixed margin below the preceding loss level.
> - $M$ — constant in the off-vertex projection bound.

## Proof

**Loss floors.** Energy dissipation gives $\int\lVert\dot\theta\rVert^2\,\mathrm dt\le\mathcal L$ at entry. By Cauchy–Schwarz the parameter norm stays $O(1/\varepsilon)$. An off-vertex positive prediction is therefore $O(\varepsilon^8)$. The small neurons together contribute $O(\varepsilon^4)$. On every uncovered input $r_i\ge1-o(1)$, giving $\mathcal L\ge D_h-o(1)$.

The same argument gives the preceding floor if removing one neuron leaves at least two. When only one remains use the [[The first neuron on the tetrahedron leaves a nonzero residual|one-neuron lower bound]]. It still applies up to $o(1)$ with tiny positive off-vertex projections. Indeed the three negative magnitudes, replacing any positive off-vertex projection by zero, sum to at least the assigned projection. The convexity bound in that proof only improves for a larger sum, and removing the tiny positive predictions costs $o(1)$ for bounded loss.

If any assigned prediction tended to zero along a subsequence, the whole prediction vector of that neuron would tend to zero. The negative magnitudes are bounded by $z_j+3M\varepsilon^3$. For $z_j\ge3M\varepsilon^3$ use $\varphi(2z_j)\le8\varphi(z_j)$ and otherwise use the parameter bound. Deleting that neuron would violate the margin below the preceding floor. This proves the positive lower bound, also at any limiting endpoint by continuity.

**Finding nearly stationary times.** Consider intervals whose scaled duration is bounded below by a positive number. Let $t_0$ be the entry time and $V=1+\lVert\theta(t_0)\rVert=o(1/\varepsilon)$. There are times at scaled distance tending to zero from entry where

$$(1+\lVert\theta\rVert)\lVert\dot\theta\rVert\to0.$$

Indeed at elapsed physical time $s$ the first factor is at most $V+C\sqrt{s}$ for a fixed $C$ by dissipation. Take $0\le s\le V/\varepsilon$, which fits inside the interval for small $\varepsilon$. The integral of $(V+C\sqrt{s})^{-2}$ over this range diverges since $1/(\varepsilon V)\to\infty$. A positive lower bound on the product would contradict bounded dissipation.

**The covered errors vanish at those times.** Write $P_{ji}=w_j^\top x_i$ and renumber so neuron $j$ is assigned vertex $j$. Differences of the projected velocities obey

$$3\dot w_j^\top(x_j-x_i)=a_j\big(r_j\varphi'(z_j)-r_i\varphi'(P_{ji})\big).$$

Here the factor three follows by taking the difference of two tetrahedral projections in $\dot w_j=(a_j/4)\sum_i r_i\varphi'(P_{ji})x_i$. The quantity $a_j\varphi'(z_j)$ is bounded below by a positive constant. For bounded $z_j$ use $z_j\varphi'(z_j)\ge2\varphi(z_j)$ and the assigned prediction bound. For large $z_j$ use $a_j\ge z_j/2$. Hence for every other vertex

$$r_j=r_i\frac{\varphi'(|P_{ji}|)}{\varphi'(z_j)}+o(1).$$

Take a subsequence on which a fixed $j$ maximizes the covered residual. Suppose its residual stays above a positive constant. For any other covered vertex the derivative ratio must then be at least $1-o(1)$, since $r_i\le r_j$. This forces $|P_{ji}|\ge(1-o(1))z_j$. Indeed $\varphi'$ increases strictly on the positive axis and for any fixed $0<\gamma<1$ the ratio $\varphi'(\gamma z)/\varphi'(z)$ stays strictly below one uniformly for $z>0$, by its limits $\gamma^2$ at zero and $\gamma$ at infinity. For every remaining vertex bounded residuals likewise force a projection magnitude at least a fixed fraction of $z_j$.

This is impossible. The three off-vertex magnitudes sum to at most $z_j+6M\varepsilon^3$, and $z_j$ is at least a constant times $\varepsilon^{1/3}$ by the assigned prediction bound and $a_j=O(1/\varepsilon)$. There is at least one other covered vertex. Thus the largest covered residual tends to zero, and the negative-part bound gives the same for all the others.

**Eliminating the remaining errors in the predictions.** The output weights give the exact identity

$$\sum_i r_i f(x_i)=4\sum_j a_j\dot a_j=o(1)$$

at the chosen times, summing over the full network. Covered terms vanish. On uncovered vertices $f(x_i)\le o(1)$ and $r_i\ge1-o(1)$. Each such prediction therefore tends to zero, even if large individual contributions cancel elsewhere. This proves the limiting loss there.

The floor and loss monotonicity give the same loss limit uniformly thereafter. Since the uncovered squared errors already sum to at least $4-h-o(1)$, this also gives the residual limit. The remaining dissipated energy is $o(1)$, so travel after the chosen times is $o(1/\varepsilon)$ by Cauchy–Schwarz. Travel before them has the same bound by their vanishing scaled delay. For intervals of vanishing scaled duration the latter argument applies directly to the entire interval. Taking subsequences covers all durations. ∎

> [!notation]
> - $t_0$ — entry time into the interval.
> - $V$ — one plus the parameter norm at entry.
> - $s$ — physical time since entry.
> - $C$ — constant in the travel estimate.
> - $P_{ji}$ — projection of the input vector $w_j$ on vertex $i$.
> - $\gamma$ — fixed fractional reduction in a positive projection.
