---
type: result
summary: At the first prediction of magnitude equal to the squared initialization scale, the earliest neurons share the contribution equally in the limit. Their signs also determine the leading correction to the crossing time.
rigor: proved
kind: corollary
assumes: ["[[Tetrahedral inputs with unit labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
quantity: ["[[Growth time of a neuron on tetrahedral inputs]]", "[[Effective number of contributing neurons]]"]
uses: ["[[Neuron contributions on the tetrahedron follow an inverse square law near the first growth time]]"]
architectures: ["[[Multilayer perceptron]]"]
implies: ["[[The neurons with the shortest growth time dominate the first predictions on tetrahedral inputs]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

On the [[Tetrahedral inputs with unit labels|tetrahedron with unit labels]], train both layers of the bias-free network $f(x)=\sum_{j=1}^m a_j\varphi(w_j^\top x)$ with $\varphi(z)=z^2\tanh z$ by [[Gradient flow (definition)|gradient flow]] on half the mean [[Squared loss|squared loss]]. Keep the width fixed. Start each unit at $\varepsilon\xi_j$, with $\xi_j$ fixed, all four entries nonzero and exactly one of smallest magnitude.

Let $T_{\min}$ be the least [[Growth time of a neuron on tetrahedral inputs|growth time]] and $J$ the set of units attaining it. For $j\in J$ take the four signs of $\xi_j$, output weight first. If their product is negative, flip the sign of the entry of smallest magnitude. Write the resulting output sign as $s_{j1}$ and the last three signs as a vector $\omega_j$. Define

$$U_j=\left(s_{j1}(\omega_j^\top x_i)^3\right)_{i=1}^4,\qquad
h_\star=\frac{1}{2c}\sqrt{\left\lVert\sum_{j\in J}U_j\right\rVert_\infty}.$$

For sufficiently small $\varepsilon>0$ a first time $t_\varepsilon$ with $\max_i|f(x_i)|=\varepsilon^2$ exists. As $\varepsilon\to0$,

$$\varepsilon^2 t_\varepsilon=T_{\min}-h_\star\varepsilon+o(\varepsilon).$$

At that time the [[Effective number of contributing neurons|individual prediction norms]] satisfy

$$\frac{C_j}{\sum_k C_k}\longrightarrow\frac{\mathbf{1}\{j\in J\}}{|J|},\qquad N_{\mathrm{eff}}\longrightarrow |J|.$$

For every $j\in J$, $w_j/\lVert w_j\rVert\to \omega_j/\sqrt{3}$.

> [!notation]
> - $\omega_j$ — last three corrected signs of neuron $j$.
> - $U_j$ — vector of cubic responses at the corrected signs, including the output sign.
> - $h_\star$ — leading coefficient of the time remaining at the first threshold crossing.
> - $a_j$ — output weight of unit $j$.
> - $\xi_j$ — fixed four-vector for neuron $j$ before multiplication by the initialization scale.
> - $h$ — remaining time in units of the initialization scale on the scaled clock.

## Proof

Apply the [[Neuron contributions on the tetrahedron follow an inverse square law near the first growth time|inverse square law]] with constant rescaled starts. Each $j\in J$ has $g_j=0$. In the leading equation only the smallest coordinate can change sign, and it does so precisely when the initial product is negative, by the growth time integral. The comparison up to $\tau_0$ and preservation of signs thereafter give the same eventual signs for the full flow up to observation.

For $h$ in any fixed closed interval of positive numbers, the proof gives, at $\tau=T_{\min}-h\varepsilon$,

$$\frac{v_j}{\varepsilon^2}=\frac{U_j}{4c^2 h^2}+o(1)\quad(j\in J),\qquad
\frac{v_j}{\varepsilon^2}=o(1)\quad(j\notin J),$$

where $v_j$ is the vector of predictions of one unit. Indeed the proof gives the vector before taking its norm, since $q_j/r_j$ tends to the corrected signs and $r_j^2$ is asymptotic to $1/(2ch\varepsilon)$ for $j\in J$. The errors tend to zero uniformly on the interval. The size cutoff in that proof can be chosen using its smallest $h$, and all bounds then hold through that latest time.

Each $U_j$ has mean $c>0$ over the sample by the cubic identity and the positive product of the corrected signs. Thus $h_\star>0$ even when different units favour different vertices. The maximum absolute network prediction divided by $\varepsilon^2$ converges uniformly on the interval to $h_\star^2/h^2$.

It remains to exclude an earlier crossing. Up to $\tau_0$ all predictions are $O(\varepsilon^4)$. From $\tau_0$ to $T_{\min}-h_+\varepsilon$ for a large fixed $h_+$, each $r_j$ for $j\in J$ increases and ends with $r_j^2$ asymptotic to $1/(2ch_+\varepsilon)$. The other units stay bounded in rescaled coordinates. Since $|\varphi(z)|\le |z|^3$, each unit contributes in absolute value at most $3\sqrt{3}\,\varepsilon^4 r_j^4$ at any vertex. The limsup of the maximum absolute prediction over this whole interval divided by $\varepsilon^2$ is therefore at most $3\sqrt{3}|J|/(4c^2h_+^2)$. Choose $h_+>2h_\star$ large enough that this is below one.

For any $0<\delta<h_\star$, the uniform limit on $[h_\star-\delta,h_+]$ stays strictly below one on $[h_\star+\delta,h_+]$ and is above one at $h_\star-\delta$. As time advances, $h$ decreases. Continuity now traps the first crossing between the times for $h_\star+\delta$ and $h_\star-\delta$, proving the expansion. At that crossing all vectors for $j\in J$ have the same positive limiting norm after division by $\varepsilon^2$, since the $U_j$ are permutations of one vector. All others have vanishing scaled norm. This proves the shares and effective count. Normalizing the last three rescaled coordinates gives the stated directions. ∎

> [!notation]
> - $h_+$ — fixed upper endpoint for the time left in units of the initialization scale.
> - $\delta$ — positive tolerance on that time.

## Remarks

This proves the [[The neurons with the shortest growth time dominate the first predictions on tetrahedral inputs|first prediction conjecture]] within its fixed-width setting. The threshold vanishes. The argument does not track contributions at a fixed positive output or through the rest of training.
