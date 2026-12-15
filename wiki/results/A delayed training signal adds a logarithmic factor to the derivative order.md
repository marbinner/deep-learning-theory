---
type: result
summary: "An initially silent coordinate can increase the derivative order needed for prediction by a logarithmic factor, with matching bounds for a fixed pair of inputs."
kind: theorem
rigor: proved
assumes: ["[[Balanced linear paths for a fixed design matrix]]", "[[Two training examples with a signal driven by the residual difference]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
quantity: ["[[Derivative order for predicting an unseen output]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Can a vanishing initial correlation change the amount of information needed to predict the final function? For the following fixed training problem it adds a factor logarithmic in width.

Use [[Balanced linear paths for a fixed design matrix]] and [[Two training examples with a signal driven by the residual difference]]. Train by [[Gradient flow (definition)|gradient flow]] at speed $M$ on half the sum of the two [[Squared loss|squared errors]]. Allow every start in the specified interval, including those with equal initial residuals. The parameters converge and interpolate in the [[Infinite training time|infinite-time limit]].

In addition to the exact initial function and its time derivatives on every input, give the $k$ largest initial path values in each group with multiplicities, $0\le k\le M$. For fixed $L\ge3$ and $0<\varepsilon\le1/2$, the [[Derivative order for predicting an unseen output]] $Q_\varepsilon$ satisfies

$$\boxed{\quad 1+Q_\varepsilon=
\Theta_{L,\varepsilon}\left(
\log(2M)\left(\frac{M}{k+1}\right)^{(L-2)/(2L)}
\right).\quad}$$

The upper bound holds for all $M,k$. The lower bound holds for $M/(k+1)$ sufficiently large depending only on $L$. The lower pair can also have identical pooled weights in each layer and identical training predictions at all times.

> [!notation]
> - $Q_\varepsilon$, $\varepsilon$ — least order for the stated observations and prediction tolerance.

## Proof

**Two integrated residuals and their difference.** Let $a=L-2$, $\gamma=L/a$ and

$$P_j(v)=\frac1M\sum_i z_{ji}^L(1-av z_{ji}^a)^{-\gamma},\qquad
T(v)=P_3(v)+P_4(v).$$

Write $\zeta_1,\zeta_2$ for the integrals of the two training residuals, starting at zero, and $s=2(\zeta_1-\zeta_2)$. The response and convergence arguments of [[The derivative order for balanced linear paths on a fixed design matrix]] use only strict positive feasibility, which the data here satisfy. The condition on initial correlations in that result first enters when recovering moments. In particular

$$A=(P_1(\zeta_1),P_2(\zeta_2),P_3(s),P_4(s))^\top,$$
$$\dot \zeta_1=5-P_1(\zeta_1)-2(T(s)-F),\qquad
\dot \zeta_2=5-P_2(\zeta_2)+2(T(s)-F).$$

All scalar arguments stay before the first pole of the corresponding functions. At the limit the two right sides vanish. At zero both are strictly positive since $P_j(0)\le z_+^L$ and $F\le2z_+^L$.

If the functions of two runs match through time derivative order $q$, then their $\zeta_1,\zeta_2,s$ have matching derivatives through order $q+1$. As in the fixed-design proof the group moments at powers $L+ai$ for $0\le i\le q$ agree between runs in each of groups one and two. If the first nonzero derivative of $s$ at zero has order $h\le q$, each of groups three and four must match moments through $i=\lfloor q/h\rfloor$. Indeed the term $s^i$ first contributes at order $hi$ with coefficient $(s^{(h)}(0)/h!)^i\ne0$ in its Taylor expansion. After subtracting the lower powers, this recovers the coefficient of $v^i$ in $P_j(v)$, a fixed positive multiple of the indicated moment.

> [!notation]
> - $a$, $\gamma$, $P_j$, $v$ — depth minus two, pole exponent, response of group $j$ and scalar argument.
> - $T$, $\zeta$, $s$ — sum of the last two responses, vector of integrated training residuals and twice the difference of its entries.
> - $q$, $h$ — matched order and order of the first nonzero derivative of the integrated difference.

**A long delay forces a small terminal signal.** For any fixed $\delta>0$ we claim that there is a constant $\kappa_\delta$, allowed to depend on $L$, such that

$$s^{(i)}(0)=0\quad(1\le i\le 1+\lceil \kappa_\delta\log(2M)\rceil)
\quad\Longrightarrow\quad |s_\infty|<\delta.$$

Write $N=\lceil \kappa_\delta\log(2M)\rceil$. Initially $\dot \zeta_1=\dot \zeta_2$, giving

$$P_1(0)-P_2(0)+4(T(0)-F)=0.$$

In the difference of the differential equations, the left side vanishes through derivative order $N$. The derivatives of $T(s)$ of orders one through $N$ vanish as well. Since $\zeta_1,\zeta_2$ agree through that order and have a common nonzero initial derivative, the derivatives of $P_1,P_2$ **of orders one through $N$** at zero agree. This follows by the same Taylor comparison as above. Thus the moments at $L+ai$ for $1\le i\le N$ agree between groups one and two of this run. Their initial values may still differ.

Suppose $|s_\infty|\ge\delta$. Use $+$ for the group among the first two with larger terminal integral and $-$ for the other. Denote these arguments by $v_+,v_-$, their difference by $v_+-v_-\ge\delta/2$, and the corresponding response increments by $G_\pm(v)=P_\pm(v)-P_\pm(0)$. Subtract the initial difference identity from its terminal counterpart. Since $T$ is strictly increasing,

$$G_+(v_+)-G_-(v_-)=-4|T(s_\infty)-T(0)|<0.$$

Also $v_->0$. Indeed if $s_\infty>0$, group two ends at a coefficient at least $5-2F$, and if $s_\infty<0$, group one ends at a coefficient at least $5-2T(0)$. In both cases this exceeds $z_+^L$.

Let $\Lambda_\pm$ be the two group maxima. Equality of the moments at power $L+aN$ implies $\Lambda_-\le M^{1/(L+aN)}\Lambda_+$. Therefore

$$a v_- \Lambda_+^a\le 1-a(\delta/2)z_-^a,\qquad
a v_- \Lambda_-^a\le \exp(1/\kappa_\delta)\,a v_- \Lambda_+^a.$$

The first inequality uses $a v_+ \Lambda_+^a<1$. For $\kappa_\delta$ large enough both products are bounded above by a fixed number strictly less than one, or the first inequality is already impossible.

Expand $(1-\omega)^{-\gamma}$ at zero on this common range $0\le \omega\le \omega_0<1$. Its series has coefficients starting at one with successive ratios $(\gamma+i)/(i+1)$ for $i\ge0$, by the differential equation $(1-\omega)f'=\gamma f$ for this scalar function. The ratio test gives uniform convergence there. At $v_-$ the moments cancel every term of the two increments through order $N$. By increasing $\kappa_\delta$ we can hold $\omega_0$ fixed and ensure that the two tails together contribute less than $L z_-^{2L-2}\delta/2$ even at $M=1$, since the prefactors are bounded by $z_+^L$. But $P'_+(v)\ge L z_-^{2L-2}$ on the interval from $v_-$ to $v_+$. This contradicts the strict inequality of increments and proves the claim.

> [!notation]
> - $\delta$, $\kappa_\delta$, $N$ — threshold for the integrated difference, constant and number of positive orders compared between two group responses.
> - $G$, $\Lambda$ — response increment and group maximum, with plus for the larger terminal argument and minus for the smaller.
> - $\omega$, $\omega_0$ — scalar argument of the power series and upper bound on its range.

**Upper bound.** Choose $\delta$ so small that $|P_3(v)-P_3(0)|<\varepsilon/2$ for $|v|<\delta$ in every group of allowed initial values. This is possible by the response formula, uniformly on the compact interval of path values and a neighborhood of zero free of poles. Use the resulting $N$ and choose

$$q=(N+1)\left\lceil C\left(\frac{M}{k+1}\right)^{1/(2\gamma)}\right\rceil$$

with $C$ sufficiently large. For two matched runs, either $s$ has all derivatives through $N+1$ zero at the start in both, or its first nonzero derivative has the same order $h\le N+1$ in both. In the first case the claim and matching order zero give the desired probe agreement. In the second, every group matches at least the first $\lfloor q/(N+1)\rfloor$ positive moment orders and order zero between runs. The polynomial approximation and row-space sign comparison in the fixed-design proof apply from these matched moments onward, with no further requirement on the initial correlations. They give the same probe guarantee for large enough $C$. This proves the upper bound.

**Lower bound, first two groups.** We construct two starts. The first two groups are the same across the starts. Within each start these groups agree on many moments while their maxima stay a fixed distance apart.

Take $D=\lfloor(\log_2 M)/5\rfloor$ and $Y_i=z_-+i/(16D)$ for $0\le i\le D$. Then $Y_D=3/16$ and extending the formula gives $Y_{4D}=z_+$. Polynomial interpolation gives, for every polynomial $\chi$ of degree at most $D$,

$$\chi(z_+)=\sum_{i=0}^D \alpha_i \chi(Y_i),\qquad
\alpha_i=\prod_{0\le j\le D,\ j\ne i}\frac{4D-j}{i-j}
=(-1)^{D-i}\binom{4D}{i}\binom{4D-i-1}{D-i}.$$

Indeed the products with $4D$ replaced by a variable give polynomials taking the coordinate values one and zero at the interpolation nodes, and agreement at $D+1$ nodes suffices. The factorial formula shows integrality. There is enough room for these multiplicities, since

$$\sum_i |\alpha_i|\le (4D)^D\sum_i\frac{1}{i!(D-i)!}
=\frac{(8D)^D}{D!}\le (8\mathrm{e})^D\le M,$$

using $\log(D!)\ge\int_1^D\log(v)\,\mathrm{d}v$. Put the positive multiplicities in group one. Put the absolute values of negative multiplicities in group two **together with one copy of $z_+$**. Applying interpolation to a constant shows both counts are equal. Pad both to $M$ with $z_-$. Now group one has maximum at most $3/16$, group two has maximum $z_+$, and their responses agree at zero through order

$$\nu=\lfloor(D-L)/a\rfloor.$$

We take $M/(k+1)$ sufficiently large throughout this construction, so $\nu$ is positive.

**Lower bound, last two groups.** Use the even and odd lists from [[Depth determines how many initial derivatives predict the final function in a parallel linear network]], with the following choices. Put $r=k+1$ and

$$J=\left\lfloor c_L(M/r)^{1/(2\gamma)}\right\rfloor,\qquad
\delta_0=z_-^a(r/(3M))^{1/\gamma},\qquad
Z=z_+\left(1-\frac{\delta_0}{100 L}\right).$$

Use nodes $z_-+(Z-z_-)(1+\cos(i\pi/J))/2$ for $0\le i\le J$, with endpoints counted once and other nodes twice. The lists of even and odd indices have length $J$ each and equal sums for polynomials of degree less than $J$ by the equally spaced angle argument in that result.

Give each of the last two groups $r$ copies of $z_+$, then $r$ copies of a whole list. Use one even and one odd group, interchanging them in the second start. Fill the remaining $M-r(J+1)$ slots in each with the **same** value in $[z_-,3/16]$ chosen so $P_3(0)=P_4(0)=F/2$. Such a value exists. The assigned slots are a fraction tending to zero as $M/r$ grows and give equal initial contributions since $J>L$. The desired average $(5/32)^L$ lies strictly between $z_-^L$ and $(3/16)^L$, so varying the common padding attains it.

The $k$ largest values agree within each group across starts and the pooled layer multisets match. The differential equations for $\zeta_1,\zeta_2$ are identical in both starts since $T$ is unchanged. Training predictions agree for all times.

> [!notation]
> - $C$, $D$, $Y_i$ — constant in the upper bound, extrapolation degree and extrapolation nodes.
> - $\chi$, $\alpha_i$, $\nu$ — interpolated polynomial, integer coefficients and matched response order in groups one and two.
> - $r$, $J$, $c_L$, $\delta_0$, $Z$ — replication count, second list length, fixed positive constant depending on depth, denominator bound and largest list node.

**Orders multiply.** At zero $T(0)=F$, and $P_1,P_2$ match through $\nu$. Thus $\zeta_1,\zeta_2$ match through $\nu+1$. Indeed if they match through order $i\le \nu$, the difference of their right sides vanishes through that order, giving the next derivative starting with equality at zero. Hence $s(t)=O(t^{\nu+2})$ as $t$ tends to zero. For $\mu=\lfloor(J-1-L)/a\rfloor$, $P_3(v)-P_4(v)=O(v^{\mu+1})$ near zero by the list identities. The probe difference is therefore

$$P_3(s(t))-P_4(s(t))=O\!\left(t^{(\nu+2)(\mu+1)}\right).$$

The fourth coefficient has the opposite difference and the first two are identical. By smoothness the functions match on every input through order $(\nu+2)(\mu+1)-1$.

**Terminal separation.** Despite the delay, groups three and four must contribute at least $2.28$ together. Indeed with $V=1/(a z_+^a)$ both $\zeta_{2,\infty}<V$ and $s_\infty<V$ because the respective groups contain $z_+$. Hence $\zeta_{1,\infty}<3V/2$. The bound $z_{1i}\le z_+/2$ gives

$$P_1(\zeta_{1,\infty})\le(3/16)^L(1-(3/2)2^{-a})^{-\gamma}\le(3/4)^L.$$

By interpolation on the first row,

$$2.28<F+\frac{5-(3/4)^L}{2}\le T(s_\infty)\le F+5/2<3.$$

In particular $s_\infty>0$. The $r$ copies of $z_+$ in each of the last two groups imply $1-a s_\infty z_+^a\ge\delta_0$. The bound on the ratio of the contribution at $Z$ to that at $z_+$ from the even and odd list construction applies unchanged. Explicitly the numerator ratio is at least $(1-\delta_0/(100L))^L$ and the factor from the denominators at least $(1+a/(100L))^{-\gamma}$, giving a product greater than $0.98$.

Write $E$ for the contribution to $T(s_\infty)$ of all entries except the $2r$ copies of $z_+$ and the $r$ copies of $Z$. The padding contributes at most $2(3/8)^L$ by the ratio $z_{ji}/z_+\le1/2$ there. At node $i\ge1$ the denominator before exponentiation is at least $i^2/(2J^2)$ since $Z-z_-\ge z_+/2$ and $\sin(i\pi/(2J))\ge i/J$. Thus

$$E\le 2(3/8)^L+4 z_+^L 2^\gamma\frac{r J^{2\gamma}}M\le 0.15,$$

using at most $2r$ copies of each node, $\sum_{i\ge1}i^{-2\gamma}\le2$ and a sufficiently small fixed $c_L$. The common maxima cancel in the gap. Each of the $3r$ excluded entries contributes at most as much as one maximum. Thus the even group exceeds the odd group at the probe by at least

$$0.98\frac{T(s_\infty)-E}{3}-E>\frac12.$$

Since $\nu+2$ grows as $\log(2M)$ and $\mu+1$ as $(M/r)^{1/(2\gamma)}$, this proves the lower bound. ∎

> [!notation]
> - $\mu$, $V$, $E$ — matched response order of the last two groups, pole at the largest allowed value and remaining contribution to their terminal sum.

## Remarks

**A pair matching through order 59.** Set $L=3$, $M=2^{30}$, $k=1$, $D=6$ and $J=15$. Then $\nu=3$ and $\mu=11$. Each of the last two groups assigns only $32$ of its slots before choosing the common padding. Even if all $32$ were set to $z_+$, using $z_-$ for the rest would give an average cube below $(5/32)^3$. Padding at $3/16$ would exceed it even if all assigned values were $z_-$. The bound above gives $E<0.142$. Thus the argument applies with $(3+2)(11+1)-1=59$ matched derivatives.

With nonzero initial correlations on every coordinate the comparison on a fixed design needs only the power of $M/(k+1)$. Here the loss of information comes from composing a high-order response difference with a signal that itself vanishes to high order. The proof of the logarithmic bound on the delay uses these two residual equations. Whether more complicated designs admit larger factors is left open.
