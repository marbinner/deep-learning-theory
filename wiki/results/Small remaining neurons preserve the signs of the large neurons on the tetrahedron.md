---
type: result
summary: Over bounded scaled times, small neurons can only weakly perturb the sign pattern and weight balance of the neurons that have grown.
rigor: proved
kind: lemma
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
uses: ["[[The first neuron on the tetrahedron leaves a nonzero residual]]"]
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

Consider a time interval of length at most $C/\varepsilon^2$. Select some active neurons. Orient each by a simultaneous reversal of both weights if needed and assign it one vertex. Write $P_i=w^\top x_i$ for its projections, $z$ for the assigned one and $s=\lVert w\rVert$. Define

$$\nu(u)=2+2u/\sinh(2u),\quad \nu(0)=3,\qquad
J(a,w)=a^2-\int_0^{s^2}\frac{\mathrm d u}{\nu(\sqrt{2u/3})}.$$

Suppose all other neurons have norm at most $C\varepsilon$, the loss is bounded and the negative part of $r$ has initial norm $O(\varepsilon^4)$. Work up to any stop on which the active neurons obey

$$z>0,\qquad s\ge c_0\varepsilon,\qquad a\ge s/2,\qquad P_i\le M\varepsilon^3\quad\text{off the assigned vertex}.$$

Here $C,c_0,M$ are fixed positive bounds. Then throughout the interval the negative part of $r$ has norm $O(\varepsilon^4)$. If additionally $\varepsilon\sup_t\lVert\theta(t)\rVert\to0$, then

- each $J$ is at least its initial value minus $o(1)$,
- each off-vertex positive projection is at most its initial positive part plus $(C_0+o(1))\varepsilon^3$, with $C_0$ independent of $M$.

These estimates are for continuation up to a possible first exit.

> [!notation]
> - $\varepsilon$ — the positive scale multiplying the starting parameters.
> - $\xi_j$ — fixed starting vector of neuron $j$ before scaling.
> - $a_j$ — output weight of neuron $j$, with $a$ for a single neuron.
> - $r$ — actual label residual vector along the full flow.
> - $z$ — activation argument or projection on the assigned vertex.
> - $P_i$ — projection of an individual input weight vector on vertex $i$.
> - $s$ — norm of an individual input weight vector.
> - $\nu$ — logarithmic slope of the activation on the positive axis.
> - $J$ — squared output weight minus the integral in the statement.
> - $u$ — integration variable for squared input norm.
> - $C$, $c_0$, $M$ — bounds on duration and inactive sizes, active size from below and off-vertex projections from above.
> - $C_0$ — upper bound on the scaled perturbation from negative residuals.

## Proof

**A bound on negative errors.** Let $A$ be the matrix with rows the prediction gradients on the four inputs, retaining only the active coordinates. Let $A_{\mathrm{rem}}$ be the corresponding matrix for the other neurons. Its entries are $O(\varepsilon^3)$. The residual obeys

$$4\dot r=-AA^\top r-A_{\mathrm{rem}}(A_{\mathrm{rem}})^\top r.$$

Each active neuron contributes to the off-diagonal entry $i,k$ of $AA^\top$ the quantity

$$\varphi(P_i)\varphi(P_k)-a^2\varphi'(P_i)\varphi'(P_k)/3.$$

This is nonpositive for small $\varepsilon$. Indeed $\varphi'$ is nonnegative. Opposite signs suffice directly. For matching signs use $|\varphi(u)|\le |u|\varphi'(u)/2$. Two negative projections have sum of magnitudes at most $z+M\varepsilon^3$ since all projections sum to zero. Their product is at most $(1+o(1))s^2/4$. A pair of positive projections has product at most $sM\varepsilon^3=o(s^2)$. In either case $a^2/3\ge s^2/12$ suffices.

Write $r=r^+-r^-$ with disjoint nonnegative parts. Then $(r^-)^\top AA^\top r^+\le0$, so

$$2\frac{\mathrm d}{\mathrm dt}\lVert r^-\rVert^2
\le-\lVert A^\top r^-\rVert^2+O(\varepsilon^6)\lVert r^-\rVert.$$

The norm of the negative part grows at most at rate $O(\varepsilon^6)$, by division where positive and continuity. Integrating the inequality again gives $\int\lVert A^\top r^-\rVert^2\,\mathrm dt=O(\varepsilon^8)$. Thus the active velocity is $A^\top r^+/4$ plus an error whose integrated norm is at most $C_0\varepsilon^3$ by Cauchy–Schwarz. This constant only uses the duration, width, initial negative part, loss and inactive size bounds.

**Projections and balance.** Under the positive part alone,

$$\dot P_i=\frac a3\left(r_i^+\varphi'(P_i)-\frac14\sum_k r_k^+\varphi'(P_k)\right).$$

Where an off-vertex projection is positive its upward speed is at most a constant times $aM^2\varepsilon^6$. The integral is $o(\varepsilon^3)$ under the additional size assumption. The integrated error gives the claimed bound.

Put $\omega=\sqrt{2/3}\,s$. Using $u\varphi'(u)=\nu(|u|)\varphi(u)$ gives under the same positive part

$$\dot J=\frac a2\sum_i r_i^+\varphi(P_i)
\left(1-\frac{\nu(|P_i|)}{\nu(\omega)}\right).$$

For exactly one positive projection, $z\ge \omega$ and every negative magnitude is at most $\omega$. Indeed $\omega^2=\sum_i P_i^2/2$ and the negative magnitudes sum to $z$. Thus all summands are nonnegative since $\nu$ decreases. In the stated region, zeroing the extra positive projections and adding their sum to $z$ changes the vector and $\omega$ by $O(M\varepsilon^3)$. The extra positive terms themselves have size $O((M\varepsilon^3)^3)$ inside the sum. Any adverse sign in another term requires $\big\lvert |P_i|-\omega\big\rvert=O(M\varepsilon^3)$. The product of $|\varphi(u)|$ with the supremum of $|\nu'|$ within distance one of $|u|$ is bounded, by exponential decay at infinity and smoothness at zero. Hence $\dot J$ is bounded below by $-O(aM\varepsilon^3)$, an integrated loss of $o(1)$. The omitted velocity contributes at most $O(\sup_t\lVert\theta(t)\rVert\varepsilon^3)$ since the gradient of $J$ grows at most linearly. ∎

> [!notation]
> - $A$ — prediction Jacobian in the active coordinates.
> - $A_{\mathrm{rem}}$ — prediction Jacobian in the remaining coordinates.
> - $\omega$ — input norm multiplied by $\sqrt{2/3}$.
