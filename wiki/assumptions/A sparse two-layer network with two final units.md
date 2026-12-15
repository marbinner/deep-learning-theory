---
type: assumption
summary: "A sparse two-layer network has two input weights for each hidden unit except one with a third input, and all existing edges in both layers are trainable."
axis: architecture
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Two-layer network]]"]
review: draft
---

For an integer $s\ge2$, write an input of dimension $d=2s+1$ as $x=(U,V,r,z)$ with $U\in\mathbb{R}^s$, $V\in\mathbb{R}^{s-1}$ and two real coordinates $r,z$. Use [[A polynomial activation with a simple zero and a double zero]] and the following sparse [[Two-layer network|two-layer network]] of width $m=s+1$.

$$\begin{aligned}
f(x;\theta)={}&\sum_{i=1}^{s-1}a_i\varphi(w_i U_i+c_i V_i)\\
&+\alpha_1\varphi(\omega_1 U_s+\rho_1 z)
+\alpha_2\varphi(\omega_2 U_s+\xi r+\rho_2 z).
\end{aligned}$$

Each scalar parameter is separately trainable, including $\xi$. There are $p=3s+4$ parameters, no biases, no other connections and no output normalization. The last two hidden units are called the final units. Only the second final unit connects to $r$.

> [!notation]
> - $s$, $U$, $V$, $r$, $z$ — length of the first input block, the two input blocks, the extra input to the second final unit and the probe coordinate.
> - $a_i$, $c_i$ — output weight and weight on $V_i$ for unit $i<s$. Its scalar input weight on $U_i$ is $w_i$.
> - $\alpha_j$, $\omega_j$, $\rho_j$, $\xi$ — output weight, weight on $U_s$ and weight on $z$ for final unit $j=1,2$, and the extra weight on $r$ in unit two.

## Remarks

The sum convention is fixed for all widths. Sparsity specifies which edges exist. An edge whose weight starts at zero is trained like any other edge.
