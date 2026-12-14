---
type: result
summary: For a single active neuron the zero sum of the inputs fixes the attainable projection ratios, and a scalar equation determines the first residual.
rigor: proved
kind: lemma
assumes: ["[[Centered tetrahedral inputs with positive labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Residual growth on a deformed tetrahedron]]"]
uses: ["[[Residual growth on a deformed tetrahedron]]", "[[After two or more neurons grow on the tetrahedron the uncovered labels determine the loss]]"]
architectures: ["[[Multilayer perceptron]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Use [[Centered tetrahedral inputs with positive labels|four centered inputs with positive labels]]. Train both layers at fixed finite width by [[Gradient flow (definition)|gradient flow]] from $\varepsilon\xi_j$ with fixed $\xi_j$ and $\varepsilon\to0$. There are no biases. Use

$$f(x)=\sum_j a_j\varphi(w_j^\top x),\qquad \varphi(z)=z^2\tanh z,\qquad
r_i=y_i-f(x_i),\qquad\mathcal L=\frac18\sum_i r_i^2.$$

Assign one neuron to vertex $j$ and assume $\sum_{i\ne j}\sqrt{y_j/y_i}>1$. For that neuron alone, oriented to have $a>0$, a positive projection $z$ on $j$ and nonpositive projections elsewhere, the infimum loss is $D_1$ from the [[Residual growth on a deformed tetrahedron|first switch]]. Every minimizing sequence has residual tending to $r^{[1]}$. This is independent of the angles and lengths of the four inputs.

The same limit describes the flow on intervals of bounded duration in $\tau=\varepsilon^2t$ under these conditions.

- At entry $\varepsilon\lVert\theta\rVert=o(1)$ and $\mathcal L\le D_0-\delta$ for fixed $\delta>0$.
- The other neurons have norm $O(\varepsilon)$ throughout. The assigned neuron satisfies $a\ge\lVert w\rVert/2$, $z>0$ and $w^\top x_i\le M\varepsilon^3$ for $i\ne j$, with fixed $M$.

Throughout, the assigned prediction stays bounded away from zero and $\varepsilon\sup_t\lVert\theta(t)\rVert=o(1)$. At any fixed positive scaled distance from entry, uniformly to the end, $r\to r^{[1]}$ and $\mathcal L\to D_1$.

> [!notation]
> - $\varepsilon$ — the positive scale multiplying the starting parameters.
> - $\xi_j$ — fixed starting vector of neuron $j$ before scaling.
> - $a_j$ — output weight of neuron $j$, with $a$ for a single neuron.
> - $r$ — actual label residual vector along the full flow.
> - $z$ — activation argument or projection on the assigned vertex.
> - $\delta$, $M$ — fixed loss margin and upper bound on scaled off-vertex projections.
> - $D_h$, $h$, $\tau$ — predicted loss, number of arrivals and scaled time.
> - $\beta$, $u_i$ — assigned prediction and negative projection ratios.

## Proof

**Minimization.** Write the assigned prediction as $\beta=a\varphi(z)$, and the other projections as $-zu_i$. The $u_i$ are nonnegative and sum to one. Every such choice is possible by the rank and centering assumptions. Since $\tanh(z)/z$ decreases strictly on the positive axis,

$$8\mathcal L\ge (y_j-\beta)^2+\sum_{i\ne j}(y_i+\beta u_i^3)^2.$$

The bound is approached by sending $z$ to zero at fixed $\beta$ and ratios. Minimize the right side over $\beta\ge0$ and the closed simplex. A minimum exists by coercivity in $\beta$. Choosing $u_i$ proportional to $1/\sqrt{y_i}$ gives $\sum_{i\ne j}y_i u_i^3=(\sum_{i\ne j}1/\sqrt{y_i})^{-2}<y_j$. Thus the derivative in $\beta$ at zero is negative for this choice, so the optimum has $\beta>0$. A zero ratio is impossible since moving a little mass to it from a positive ratio strictly improves the objective.

Stationarity on the simplex makes $u_i^2(y_i+\beta u_i^3)$ common to all three vertices. Multiplying by $u_i$ and summing identifies the common value as $y_j-\beta$ by stationarity in $\beta$. This gives exactly the unique first switch. By compactness, minimizing sequences approach these parameters. The excess of each squared error over its lower bound vanishes. In particular $z\to0$ since for $0<u<1$ the ratio $\varphi(zu)/\varphi(z)$ strictly exceeds $u^3$ for $z>0$ and tends to $u^2$ at infinity. This proves the residual assertion.

**Small extra predictions.** Bounded dissipation and Cauchy–Schwarz give $\lVert\theta\rVert=O(1/\varepsilon)$ over the stated intervals. Small neurons contribute $O(\varepsilon^4)$ and positive off-vertex predictions at most $O(\varepsilon^8)$. Replace each such projection by zero. The remaining negative magnitudes now sum to at least $z$, so shrinking them proportionately to sum to $z$ only improves the squared errors. This proves the same floor up to $o(1)$, and near equality still implies the same residual limit by the vanishing excess in each term. These compactness arguments are uniform for labels in a small closed neighborhood of one, by subsequences and continuity of the unique scalar root.

The assigned prediction is bounded above by bounded loss. If it approached zero, all predictions would vanish, contradicting the entry margin. Indeed the negative magnitudes are at most $z+3M\varepsilon^3$, so use $\varphi(2z)\le8\varphi(z)$ for $z\ge3M\varepsilon^3$ and the parameter bound otherwise. It follows that $z\ge c\varepsilon^{1/3}$ for some $c>0$, and $z$ is bounded above by $a\ge\lVert w\rVert/2$ and the prediction bound.

**Selecting the infimum dynamically.** On intervals of scaled duration bounded below, take times at scaled distance $o(1)$ from entry with

$$(1+\lVert\theta\rVert)\lVert\dot\theta\rVert=o(1).$$

As in the [[After two or more neurons grow on the tetrahedron the uncovered labels determine the loss|several-neuron argument]], set $V=1+\lVert\theta_{\mathrm{entry}}\rVert=o(1/\varepsilon)$. At elapsed time $s$ the first factor is at most $V+C\sqrt{s}$ by dissipation. The integral of $(V+C\sqrt{s})^{-2}$ up to $V/\varepsilon$ diverges as $\varepsilon\to0$, so a positive lower bound on the product would contradict bounded dissipation.

Write $P_i=w^\top x_i$. At those times

$$4\dot w=a\sum_i r_i\varphi'(P_i)x_i,\qquad
4a\dot a=a\sum_i r_i\varphi(P_i)=o(1).$$

The kernel of the matrix with columns $x_i$ consists of constant vectors. Hence the coefficients in the first sum including $a$ differ by $o(1)$. Divide by $a\varphi'(z)$, bounded below since $z\varphi'(z)\ge2\varphi(z)$. Pass to subsequences on which $z,\beta$ and the ratios $-P_i/z$ converge. Denote their limits by the same symbols and $u_i$ respectively. The ratios are nonnegative in the limit and sum to one.

Suppose the limiting $z$ is positive. At least one ratio is positive, so $r_j=r_i\varphi'(zu_i)/\varphi'(z)>0$ in the limit for that $i$. The same equation forces all ratios positive. The output equation requires $r_j=\sum_{i\ne j} r_i\varphi(zu_i)/\varphi(z)$. But for $\nu(z)=z\varphi'(z)/\varphi(z)=2+2z/\sinh(2z)$,

$$\frac{\varphi(zu_i)}{\varphi(z)}
=u_i\frac{\varphi'(zu_i)}{\varphi'(z)}\frac{\nu(z)}{\nu(zu_i)}
<u_i\frac{\varphi'(zu_i)}{\varphi'(z)}.$$

This contradicts the output equation. Thus $z\to0$. The derivative ratios then tend to $u_i^2$, giving the scalar system above and the unique minimizing residual.

Loss monotonicity and the floor now give the uniform conclusion after the selected times. The energy remaining on the interval is $o(1)$, hence travel is $o(1/\varepsilon)$ by Cauchy–Schwarz. Before those times, or on an entire interval of vanishing scaled duration, the same travel bound follows directly from bounded dissipation. Subsequences cover all interval lengths. ∎

> [!notation]
> - $c$, $C$ — positive constants in the projection and travel bounds.
> - $V$, $s$ — one plus parameter norm at entry and elapsed physical time.
> - $P_i$ — projection on vertex $i$.
> - $\nu$ — logarithmic slope of the activation on the positive axis.
