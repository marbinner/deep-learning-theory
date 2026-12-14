---
type: result
summary: A correction to the radial balance integral keeps the output weight large enough when the six edges of the centered tetrahedron have different lengths.
rigor: proved
kind: lemma
assumes: ["[[Centered tetrahedral inputs with positive labels]]", "[[Fixed finite width]]", "[[Initialization at a vanishing scale]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]", "[[Gradient flow (definition)]]"]
uses: ["[[Small remaining neurons preserve the signs of the large neurons on the tetrahedron]]"]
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

Suppose the inputs are sufficiently close to the [[Tetrahedral inputs with unit labels|regular tetrahedral inputs]]. No restriction on label differences is needed here. Select active neurons on an interval of length at most $C/\varepsilon^2$ with bounded loss and initial negative residual part of norm $O(\varepsilon^4)$. All other neurons have norm at most $C\varepsilon$. Assign each active neuron a vertex $j$ and orient it by reversing both weights together if needed. Write $s=\lVert w\rVert$, $P_i=w^\top x_i$, $z=P_j$. Work up to any stop on which

$$z>0,\qquad s\ge c_0\varepsilon,\qquad a\ge s/2,\qquad P_i\le M\varepsilon^3\quad(i\ne j).$$

Here $C,c_0,M$ are fixed positive constants. The negative residual part stays $O(\varepsilon^4)$. If also $\varepsilon\sup_t\lVert\theta(t)\rVert=o(1)$, each off-vertex positive projection is at most its initial positive part plus $(C_0+o(1))\varepsilon^3$ with $C_0$ independent of $M$. For each assignment there is a function $F_j$ of the input weights alone such that throughout the stopped interval

$$s^2/3\le F_j(w)\le s^2/2,\qquad
J=a^2-F_j(w)\ge J_{\mathrm{entry}}-o(1).$$

> [!notation]
> - $\varepsilon$ — the positive scale multiplying the starting parameters.
> - $\xi_j$ — fixed starting vector of neuron $j$ before scaling.
> - $a_j$ — output weight of neuron $j$, with $a$ for a single neuron.
> - $r$ — actual label residual vector along the full flow.
> - $z$ — activation argument or projection on the assigned vertex.
> - $P_i$, $s$ — projection on vertex $i$ and input weight norm.
> - $C$, $c_0$, $M$ — duration and size bounds, lower size bound and projection bound.
> - $C_0$ — bound for the integrated perturbation in units of cubed initialization scale.
> - $F_j$, $J$ — input correction built from the radial integral $F$ and balance function for assignment $j$.

## Proof

**Residuals and projections.** Let $A$ be the prediction Jacobian restricted to active coordinates. Each active neuron contributes

$$\varphi(P_i)\varphi(P_k)+a^2\varphi'(P_i)\varphi'(P_k)x_i^\top x_k$$

to entry $i,k$ of $AA^\top$. For $i\ne k$ this is nonpositive. Indeed the dot products are negative and $|\varphi(u)|\le|u|\varphi'(u)/2$. Put $e=M\varepsilon^3$. Two negative magnitudes have product at most $(z+3e)^2/4$ by centering. Two positive projections have product $O(se)=o(s^2)$. Thus $a\ge s/2$ suffices because $\max_i\lVert x_i\rVert^2<4\min_{i\ne k}(-x_i^\top x_k)$ near the regular inputs.

Write $r=r^+-r^-$ in disjoint nonnegative parts. The other Jacobian entries are $O(\varepsilon^3)$, so $4\dot r=-AA^\top r+O(\varepsilon^6)$. As in the [[Small remaining neurons preserve the signs of the large neurons on the tetrahedron|regular sign estimate]],

$$2\frac{\mathrm d}{\mathrm dt}\lVert r^-\rVert^2\le-\lVert A^\top r^-\rVert^2+O(\varepsilon^6)\lVert r^-\rVert.$$

Dividing where positive bounds growth of the norm by $O(\varepsilon^6)$, proving the first claim. Integration then gives $\int\lVert A^\top r^-\rVert^2\,\mathrm dt=O(\varepsilon^8)$. The active velocity differs from $A^\top r^+/4$ by an error of integrated norm $O(\varepsilon^3)$ by Cauchy–Schwarz, independently of $M$. Under the positive part alone the upward speed of a positive off-vertex projection is $O(a M^2\varepsilon^6)$ since all cross dot products are negative. The additional size condition makes its integral $o(\varepsilon^3)$. This proves the projection bound.

**Geometry of the correction.** It remains to control weight balance under $r^+$. In the regular case a single radial integral separates the assigned projection from all the negative magnitudes. Under deformation the scale where these two coincide depends on which negative vertex carries all the mass.

For each $i\ne j$ let $\nu_i$ have projections $1$ at $j$, $-1$ at $i$ and zero elsewhere. These vectors exist uniquely by centering and rank. Put

$$h_i=-P_i,\quad w=\sum_{i\ne j}h_i \nu_i,\quad z=\sum_{i\ne j}h_i,\quad
D_i=\lVert \nu_i\rVert,\quad D=\max_{i\ne j}D_i,\quad \delta_i=D-D_i.$$

At the regular inputs the lengths are $\sqrt{3/2}$ and pairwise cosines are $1/2$, by the projection identities. Thus the lengths remain bounded above and below and the cosines stay in a compact subinterval of $(0,1)$. Write

$$\rho_i^2=\sum_{k\ne i,j}(h_k^+)^2,\qquad \zeta_i=\rho_i^2/s^2.$$

In this proof $c,C$ in inequalities denote positive constants which may change, uniformly for nearby inputs. The triangle inequality and projection onto $\nu_i/D_i$ give

$$s\le Dz+Ce,\qquad s\ge D_i h_i+c \rho_i-Ce.$$

Here $h_i\ge-e$. Choose a small fixed $\omega>0$. The regions $\rho_i\le2\omega s$ are disjoint for small $\varepsilon$, since in each $h_i$ is comparable to $s$ and the others are small. In such a region

$$s\le D_i z-c \rho_i+Ce.$$

Indeed expanding the norm at $h_i \nu_i$ gives a linear term for each other positive $h_k$ with coefficient $D_k$ times the corresponding cosine, uniformly less than $D_i$. The quadratic error $O((\rho_i+e)^2/s)$ is absorbed by reducing $\omega$ since $e/s=o(1)$. Conversely $h_i>s/D$ implies $\rho_i\le C\delta_i s+Ce$ by the projection bound. This is less than $\omega s$ for sufficiently close inputs and small $\varepsilon$.

**Construction.** For $u\ge0$ set

$$g(u)=(2+2u/\sinh(2u))^{-1},\quad g(0)=1/3,\qquad
F(s,D)=\int_0^{s^2}g(\sqrt{v}/D)\,\mathrm d v.$$

Thus $\varphi(u)=u\varphi'(u)g(|u|)$ for real $u$. Take a smooth nonincreasing cutoff $\chi$ equal to one through $\omega^2$ and zero from $4\omega^2$ onwards. Set

$$\psi(\rho)=\exp(-4(\sqrt{1+\rho^2}-1)),\quad
\mu_i=\chi(\zeta_i)\psi(\rho_i),\quad
\Delta_i=F(s,D_i)-F(s,D),$$

$$F_j(w)=F(s,D)+\sum_{i\ne j}\mu_i\Delta_i.$$

This is continuously differentiable for $s>0$ since the cutoff uses squared positive parts. At most one correction is active. The range of $g$ gives the stated bounds. Direct differentiation gives $g'>0$ on the positive axis, with $g'(u)$ comparable to $u$ on bounded intervals. At infinity $1/2-g(u)$ and $g'(u)$ are comparable to $(1+u)\exp(-2u)$. Differentiating $F$ in its second variable and integrating therefore gives

$$0\le\Delta_i\le C\delta_i\min(s^4,1),\qquad
\Delta_i\ge c\delta_i\quad(s\ge1).$$

Also $\lVert\nabla F_j\rVert=O(s)$ since $\lVert\nabla\mu_i\rVert=O(1+1/s)$.

**Directional inequalities.** Write $\partial_k$ for the derivative along $x_k$ in weight space. We show for every vertex

$$\varphi'(P_k)\left(2P_k g(|P_k|)-\partial_k F_j\right)\ge-Ce.$$

Outside the correction regions the derivative is $2P_k g(s/D)$. The inequalities $z\ge s/D-Ce$ and $h_k\le s/D$ suffice by monotonicity. In this and the following comparisons, a discrepancy $O(e)$ between arguments comparable to $s$ costs $O(e)$ even after multiplication by $|P_k|\varphi'(P_k)$, by exponential decay of $g'$ at infinity. An off-vertex positive projection always satisfies the claim directly since its slope is $O(M^2\varepsilon^6)$ and $s=O(1/\varepsilon)$.

Inside the region for $i$ we have

$$\partial_k F_j=2P_k\bar g+\Delta_i\partial_k\mu_i,\qquad
\bar g=(1-\mu_i)g(s/D)+\mu_i g(s/D_i).$$

For $k=i,j$, $\partial_k \rho_i^2\ge c \rho_i$ since $-x_k^\top x_{k'}$ is uniformly positive for every index $k'$ in the sum. Differentiating the denominator of $\zeta_i$ costs at most $C \rho_i^2/s$ in its numerator. Reducing $\omega$ ensures $\partial_k\mu_i\le0$. The assigned projection now satisfies the claim by $z\ge s/D_i-Ce$.

For the dominant negative magnitude $h_i$ only $h_i>s/D$ needs attention, and then $\chi=1$. Fix a large cutoff $N$. For $s\le N$ the projection bound gives

$$g(s/D_i)-g(h_i)\ge c_N s \rho_i-C_N e.$$

The loss in replacing $g(s/D_i)$ by $\bar g$ is at most $C_N\delta_i s^2 \rho_i^2$ since $1-\psi(\rho_i)=O(\rho_i^2)$. Choose $\delta_i$ sufficiently small to absorb this into the positive term.

For $s\ge N$ the radial term at $g(s/D_i)$ is still acceptable up to the $O(e)$ error after multiplication by the slope. Before multiplication, its adverse change from mixing is bounded by

$$C\delta_i s^3\exp(-c s)\min(1,\rho_i^2),$$

using the bound on $g'$ with $c$ independent of $\omega$. The helpful term $-\Delta_i\partial_i\mu_i$ is at least $c'\delta_i\psi(\rho_i)\rho_i/\sqrt{1+\rho_i^2}$ by the lower bound on $\partial_i \rho_i^2$. This absorbs the change. Indeed $\psi(\rho_i)\ge\exp(-8\omega s)$, so take $8\omega<c$ first, then $N$ large, then the deformation small as in the bounded case.

Finally consider a different negative magnitude $h_k\le \rho_i$. Only the term indexed by $k$ can decrease $\rho_i^2$ in direction $x_k$, and $\partial_k s^2=-2h_k$. Thus $(\partial_k\mu_i)^+\le C h_k(1+s^{-2})\psi(\rho_i)$. The available radial slack is at least

$$2h_k(g(s/D)-g(h_k))\ge c h_k\min(s^2,1)\exp(-2h_k).$$

For bounded $s$ this follows from $g'(u)$ comparable to $u$ and $h_k\le2\omega s$. For large $s$ integrate $g'$ over $[h_k,h_k+1]$ inside $[h_k,s/D]$. Since $\psi(\rho_i)\le \exp(4-4\rho_i)$, the bound on $\Delta_i$ makes the adverse term smaller than this slack for sufficiently small $\delta_i$. This proves all directional inequalities.

**Integration.** For the positive residual velocity, $\dot J$ is the sum of these four left sides weighted by $a r_k^+/4$. Its possible decrease is at most $O(a e)$ per unit time, integrating to $o(1)$ by the size condition. The omitted velocity costs at most $O(\varepsilon^3\sup_t\lVert\theta(t)\rVert)=o(1)$ by the gradient bound. ∎

> [!notation]
> - $A$ — prediction Jacobian on the active parameters.
> - $e$ — upper bound on a positive off-vertex projection.
> - $\nu_i$, $D_i$ — vector with opposite unit projections, its length and the greatest such length.
> - $\delta_i$, $h_i$ — length deficit and negated projection.
> - $\rho_i$, $\zeta_i$ — norm of the other negative magnitudes and its square divided by the squared weight norm.
> - $\omega$, $\chi$ — angular cutoff scale and cutoff function.
> - $g$, $\bar g$ — reciprocal logarithmic slope and its weighted average.
> - $\Delta_i$ — increment of the radial integral at the shorter length.
> - $u$, $v$ — scalar arguments of the slope and integral.
> - $\psi$, $\mu_i$ — decay function and correction weight.
> - $N$ — fixed large norm separating the estimates.
