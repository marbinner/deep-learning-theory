---
type: result
summary: "Two nonorthogonal inputs can drive every coordinate differently while prediction still requires a growing number of derivatives at each fixed depth above two."
kind: theorem
rigor: proved
assumes: ["[[Balanced linear paths for a fixed design matrix]]", "[[Two overlapping examples with four distinct coordinate signals]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
quantity: ["[[Derivative order for predicting an unseen output]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Use [[Balanced linear paths for a fixed design matrix]] and [[Two overlapping examples with four distinct coordinate signals]]. At every width train by [[Gradient flow (definition)|gradient flow]] at speed $M$ on half the sum of the two [[Squared loss|squared errors]]. Observe the initial function, its successive time derivatives on every input and the $k$ largest initial path values in each group with multiplicities, $0\le k\le M$.

For depth $L\ge3$ and fixed $0<\varepsilon\le1$, the [[Derivative order for predicting an unseen output]] $Q_\varepsilon$ for the third coordinate satisfies

$$\boxed{\quad 1+Q_\varepsilon=
\Theta_{L,\varepsilon}\left(\left(\frac{M}{k+1}\right)^{(L-2)/(2L)}\right).\quad}$$

The lower bound still holds if the complete multiset of initial weights in every layer is given too. It uses pairs for which the training residual changes direction already at the start. No two of the four scalar signals driving the groups in either network are proportional as functions of time. Both networks interpolate in the [[Infinite training time|infinite-time limit]].

> [!notation]
> - $Q_\varepsilon$, $\varepsilon$, $q$ — least order, tolerance and a proposed observation order.

## Proof

The vector $(5/4,7/4,1/2,1/2)^\top$ interpolates, and every initial coefficient is in $(0,z_+^L]$. Both initial residuals are positive, so all four initial column correlations are positive. Thus [[The derivative order for balanced linear paths on a fixed design matrix]] proves convergence, interpolation and the upper bound.

Use the response functions from that result. Write $a=L-2$, $\gamma=L/a$,
$$s=X^\top u,\qquad \dot u=y-XA(t),\quad u(0)=0,\qquad
A_j(t)=P_j(s_j(t)),\qquad
P_j(v)=\frac{1}{M}\sum_i\frac{z_{ji}^L}{(1-a v z_{ji}^a)^\gamma}.$$

**Construction.** Write $r=k+1$. We treat sufficiently large $M/r$, since $1+Q_\varepsilon\ge1$ handles a bounded ratio. In groups one and two take $r$ copies of $z_+$ and fill out the groups with $z_-$. For groups three and four define

$$J=z_+2^{-1/a},\qquad \delta=J^a\left(\frac{r}{2M}\right)^{1/\gamma},\qquad
Z=J\left(1-\frac{\delta}{100L}\right).$$

For an integer $N>2L-2$ with $r(1+64N)\le M$ use

$$Z_i=z_-+(Z-z_-)\frac{1+\cos(i\pi/N)}2,\qquad 0\le i\le N.$$

Take the even and odd lists, counting endpoints once and interior points twice. As proved by summing over the equally spaced angles in [[Depth determines how many initial derivatives predict the final function in a parallel linear network]], these lists each have length $N$ and agree on sums of all polynomials of degree less than $N$.

Both groups three and four have $r$ copies of $J$, then $64r$ copies of one whole list, then $M-r(1+64N)$ copies of $z_-$. Here $3/16\le J<z_+$, so these initial values are admissible. Put the even list in group three and the odd list in group four in one network, reversing the assignment in the other. This gives the claimed agreement of the largest $k$ entries in each group and of each pooled layer multiset. The moment characterization in the fixed-design result gives matching function derivatives through all orders $q$ with $L+aq<N$.

> [!notation]
> - $a$, $\gamma$, $s$, $u$, $P_j$, $v$ — depth minus two, pole exponent, integrated coordinate signals, integrated residual, response of group $j$ and scalar argument.
> - $r$, $J$, $\delta$ — count of common maxima, maximum in groups three and four (with $J_j$ the maximum in group $j$), and a lower bound on their terminal denominators before exponentiation.
> - $Z$, $N$ — largest list node and list length, with $Z_i$ the node at angle $i\pi/N$.

**The signal directions.** Write $e=y-XA(t)$ for the residual. At zero let $D_j=P'_j(0)$. The construction gives $D_1=D_2$ and $D_3=D_4>0$, since the latter use the matched power $2L-2$. Differentiating at the start gives

$$\dot e=-X\operatorname{diag}(D_j)X^\top e,\qquad
e_1\dot e_2-e_2\dot e_1=D_4\left(\tfrac74(e_2^2-e_1^2)-2e_1e_2\right).$$

Here $1<e_2/e_1\le3/(2-(5/2)z_+^L)<1.61$, using $e_2-e_1=1-A_4(0)>0$. Thus the last display has strictly negative second expression. As $e(0)$ and $\dot e(0)$ span the plane and the columns are pairwise nonproportional, the four signals $\dot s_j$ are pairwise nonproportional.

**How the four largest contributions are linked.** Use $s,A$ now for the limits. Put $J_1=J_2=z_+$, $J_3=J_4=J$ and

$$\omega_j=1-a s_j J_j^a>0,\qquad U_j=\frac rM J_j^L \omega_j^{-\gamma}.$$

Thus $U_j$ is the contribution of the $r$ largest entries. The columns of $X$ and $J^a=z_+^a/2$ give

$$\omega_3=(\omega_1+\omega_2)/2,\qquad \omega_4=(\omega_1+3\omega_2)/4.$$

Consequently

$$U_3^{-1/\gamma}=U_1^{-1/\gamma}+U_2^{-1/\gamma},\qquad
U_4\le8U_3,\qquad U_3\le(3/2)^3 U_4,$$

since $1<\gamma\le3$ and $1/2\le \omega_4/\omega_3\le3/2$. As $A_3,A_4\le2$ by interpolation and positivity, $\omega_3,\omega_4\ge\delta$.

> [!notation]
> - $e$, $D_j$ — training residual and initial slope of a group's response function.
> - $\omega_j$, $U_j$ — terminal denominator at group maximum $J_j$ before exponentiation and contribution of all those maxima.

**The other entries.** The single-path contribution at $Z$ in an even group $j$, relative to that at $J$, is at least

$$\left(1-\frac{\delta}{100L}\right)^L
\left(1+\frac{a}{100L}\right)^{-\gamma}
\ge (99/100)^2>0.98.$$

Indeed $1-a s_j Z^a=\omega_j(Z/J)^a+1-(Z/J)^a\le \omega_j+a\delta/(100L)$, and the last lower bound uses tangent lines and $a\gamma=L$.

Since $a s_j<J_j^{-a}$, the contribution of all padding entries in a group is bounded by

$$\left(\frac{z_-}{1-z_-/J_j}\right)^L.$$

This follows from $1-(z_-/J_j)^a\ge1-z_-/J_j$ and $a\ge1$. The bound is $(3/16)^L<0.01$ in groups one and two, and at most $(3/8)^L$ in groups three and four. In the latter two, at $i\ge1$,

$$1-a s_j Z_i^a\ge1-Z_i/J
\ge\frac14\sin^2(i\pi/(2N))\ge\frac{i^2}{4N^2},$$

using $Z-z_-\ge J/4$. There are at most $128r$ copies of each such node in a group. The contribution of the padding and these nodes in either group is at most

$$E=(3/8)^L+256\,4^\gamma J^L\frac{rN^{2\gamma}}M,$$

since $\sum_{i\ge1}i^{-2\gamma}\le2$ by integral comparison. Choose $N=\lfloor c_L(M/r)^{1/(2\gamma)}\rfloor$ with a sufficiently small fixed $c_L>0$. Then $E\le0.1$ and the size conditions hold for large $M/r$.

**Separate the predictions.** Thus $A_j\ge(1+64\cdot0.98)U_j=63.72U_j$ in the even group, and $A_j\le0.1+U_j$ in the odd one.

* If group three is even, suppose $A_3\le1.25$. Then $U_3<0.0197$ and $A_4\le0.1+8 U_3<0.258$. Interpolation gives
  $$U_1\ge 2-A_3-A_4/2-0.01>0.61,\qquad
  U_2\ge3-A_3-3A_4/2-0.01>1.35.$$
  The inverse-power identity forces $U_3\ge\min(U_1,U_2)/2^\gamma>0.61/8$, a contradiction. Hence $A_3>1.25$.
* If group four is even, $U_4\le2/63.72$, so $A_3\le0.1+(3/2)^3U_4<0.21$.

The probe gap exceeds one. Thus all orders through $\lfloor(N-1-L)/a\rfloor$ fail. This gives the lower bound with exponent $1/(2\gamma)=(L-2)/(2L)$. ∎

> [!notation]
> - $E$, $c_L$ — upper bound on the contribution of padding and list nodes other than the largest, and a depth-dependent constant in the choice of list length.

## Remarks

**A finite example.** At $L=4$, $M=2^{24}$, $k=1$, $N=9$, the bound gives $E<0.036$. The initial functions and first two time derivatives match, the maximum and its multiplicity match in each group, and the terminal predictions on the probe differ by more than one.

This construction uses coordinated initializations. It does not imply such a gap for typical random weights. With four distinct signals, the argument needs agreement at the start only through the stated order. The two complete training trajectories need not agree.
