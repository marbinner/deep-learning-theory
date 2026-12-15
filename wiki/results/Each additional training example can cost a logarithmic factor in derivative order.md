---
type: result
summary: "With n fixed training rows and only the first residual initially nonzero, the least derivative order on one family includes the (n−1)-st power of log width."
kind: theorem
rigor: proved
assumes: ["[[Balanced linear paths for a fixed design matrix]]", "[[A fixed chain of training examples with equal downstream labels]]", "[[Only the first training residual is initially nonzero]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
quantity: ["[[Derivative order for predicting an unseen output]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

Consider [[Balanced linear paths for a fixed design matrix]] of depth $L\ge3$ on [[A fixed chain of training examples with equal downstream labels]]. Require [[Only the first training residual is initially nonzero]]. Run [[Gradient flow (definition)|gradient flow]] at speed $M$ on half the sum of the [[Squared loss|squared errors]]. Use the [[Infinite training time|limiting predictions]] at each width.

Let $Q_\varepsilon$ be the [[Derivative order for predicting an unseen output]] for the last plus coordinate when the largest $k$ initial path values in every group, with multiplicities, are also given, $0\le k\le M$. For every fixed $n\ge2$, $L\ge3$ and $0<\varepsilon\le1/2$,

$$\boxed{\quad 1+Q_\varepsilon
=\Theta_{n,L,\varepsilon}\left(
(\log(2M))^{n-1}\left(\frac{M}{k+1}\right)^{(L-2)/(2L)}
\right).\quad}$$

The upper bound is uniform in $M,k$. The lower bound applies when $M/(k+1)$ is sufficiently large for the fixed sample size and depth. That bound holds even for identical training predictions at all times and identical pooled initial weights in each layer.

> [!notation]
> - $Q_\varepsilon$, $\varepsilon$, $q$ — least order, tolerance and proposed number of matched time derivatives.
> - $F$ — common label after the first example.

## Proof

Use [[How derivative orders propagate along a chain of training examples]] with $\psi=1/6$. Write $a=L-2$, $\gamma=L/a$, $v_{i,\pm}=\zeta_i\pm\psi\zeta_{i+1}$ for the two arguments and $P_{i,\pm}$ for their response functions. The increments are $G_j(v)=P_j(v)-P_j(0)$ where $j=(i,\pm)$. The first unequal positive response order $h_i$ determines when the next integrated residual starts by $\nu_{i+1}=1+h_i\nu_i$.

**If two responses agree to many orders, their influence on later rows is small.** In this part suppress time arguments at convergence. All $|v_j|$ and terminal coefficients have bounds independent of $M$ by the potential and sign estimates of [[The derivative order for balanced linear paths on a fixed design matrix]]. Those estimates use positive feasibility and the uniform interval of initial values. Each $P'_j$ is uniformly bounded below by a positive constant on the segment from zero to its terminal argument, by the path formula, $z_{jk}\ge z_-$ and the bound on $|v_j|$.

For $1\le i<n$, take the inner product of the last $n-i$ interpolation equations minus the corresponding initial identities with $(\zeta_{i+1},\ldots,\zeta_n)$. This gives

$$0=\psi\zeta_{i+1}
\big(G_{i,+}(v_{i,+})-G_{i,-}(v_{i,-})\big)
+\sum_{k'>i}\sum_{\pm} v_{k',\pm}G_{k',\pm}(v_{k',\pm}).$$

Indeed pair $i$ reaches only the first of these rows, and every later pair is included in full. The double sum is nonnegative and dominates a positive constant times $\zeta_n^2$ by the lower derivative bound in the final pair. The absolute value of the first term is at most a constant times $|\zeta_{i+1}|$. Consequently there is a fixed $\delta>0$ such that $|\zeta_{i+1}|<\delta$ implies that the final probe differs from its initial value by less than $\varepsilon/2$. Here we use the uniform continuity near zero of the response functions over all allowed starts, immediate from their common formula.

We show that $h_i>N=\lceil C\log(2M)\rceil$ implies $|\zeta_{i+1}|<\delta$ for $C$ sufficiently large. Suppose otherwise and call the larger and smaller arguments in pair $i$ $v_{\mathrm{hi}},v_{\mathrm{lo}}$ with corresponding increments $G_{\mathrm{hi}},G_{\mathrm{lo}}$. Then $v_{\mathrm{hi}}-v_{\mathrm{lo}}\ge 2\psi\delta$. The identity above requires $G_{\mathrm{hi}}(v_{\mathrm{hi}})\le G_{\mathrm{lo}}(v_{\mathrm{lo}})$.

But the moments of positive orders one through $N$ agree in this pair, meaning powers $L+ak$ for $1\le k\le N$. At the smaller argument the two increments can therefore be made arbitrarily close by choosing $C$ large.

* If $v_{\mathrm{lo}}\ge0$, the maximum in the group at the smaller argument is at most $M^{1/(L+aN)}$ times that in the other group by the last matched moment. Throughout the latter group, $a v_{\mathrm{lo}} z^a\le1-2a\psi\delta z_-^a$ since $v_{\mathrm{hi}}$ is before the pole. For the other group the same upper bound multiplied by $\exp(1/C)$ suffices. Thus for large $C$ both are below a fixed constant less than one. The power series for $(1-\omega)^{-\gamma}-1$ converges uniformly there and the first $N$ powers cancel after multiplying by $z^L$, substituting $\omega=a v_{\mathrm{lo}} z^a$ and averaging, as in [[A delayed training signal adds a logarithmic factor to the derivative order]].
* If $v_{\mathrm{lo}}<0$, $\omega$ instead lies in a fixed interval $[-D,0]$. On it expand $(1-\omega)^{-\gamma}$ as $(1+D)^{-\gamma}$ times the series for the same power at argument $(D+\omega)/(1+D)$. This interval of new arguments stays in $[0,1)$. Subtract the value of each partial sum at $\omega=0$. We obtain polynomials with zero constant term converging uniformly to the desired increment factor, so again the matched positive moments suffice.

Meanwhile evaluating $G_{\mathrm{hi}}$ first at $v_{\mathrm{lo}}$ and then at $v_{\mathrm{hi}}$ increases it by at least a fixed positive number from the same slope bound on the bounded range before the pole. This contradicts the required ordering, proving the claim.

> [!notation]
> - $a$, $\gamma$, $P_j$, $G_j$, $v$ — depth minus two, pole exponent, response, increment and scalar argument.
> - $\zeta$, $\nu_i$, $h_i$ — integrated residual vector, first nonzero order of its entry $i$ and first unequal positive response order in pair $i$.
> - $\delta$, $N$, $C$ — threshold on the integrated residual, number of positive response orders and a constant independent of width.
> - $\omega$, $D$ — series argument and bound for its negative range.

**Upper bound.** Take

$$q=(N+1)^{n-1}\left\lceil C_1\left(\frac{M}{k+1}\right)^{1/(2\gamma)}\right\rceil$$

with $C_1$ large enough. For two matched runs, start at $\nu_1=1$. While all previous $h_i$ have been at most $N$ in both runs and agreed across them, $\nu_i\le(N+1)^{i-1}$ is shared. At $i<n$ the two response functions of that pair therefore match across runs through at least order $N$, by the derivative observation in the propagation result. Hence either $h_i>N$ in both, or $h_i$ is identical and at most $N$. In the first case both probes are within $\varepsilon/2$ of their common initial value at convergence.

If this never happens, $\nu_n\le(N+1)^{n-1}$ and all groups match moments to order at least the ceiling in the display. The polynomial approximation and terminal comparison in the fixed-design result now give probe agreement within $\varepsilon$. They only require matched moments, common largest values and uniform bounds on the arguments and coefficients. This proves the upper bound.

**Pairs that attain the delay.** Write $r=k+1$. For sufficiently large $M/r$, use the integer extrapolation in the delayed-signal result for every pair $i<n$. In detail, put $D_0=\lfloor(\log_2 M)/5\rfloor$. Represent evaluation at $z_+$ on polynomials of degree at most $D_0$ by evaluation at the $D_0+1$ equally spaced points from $z_-$ through $3/16$. The integer interpolation coefficients and their absolute sum bound $(8\mathrm{e})^{D_0}$ are proved in that result. Put the positive multiplicities in the plus group. Put the negative ones with signs reversed, together with one copy of $z_+$, in the minus group. This gives equal counts and matching moments through power $D_0$. The fraction assigned so far tends to zero, since $8\mathrm{e}<2^5$. Fill the remaining slots with the same value in $[z_-,3/16]$ to give both groups initial coefficient $F/2$. This is possible since $(5/32)^L$ is strictly between the endpoint powers. In particular $h_i>\lfloor(D_0-L)/a\rfloor$ for every such pair.

For the last pair use the even and odd cosine lists of the same delayed-signal construction. Choose

$$J=\left\lfloor c_L(M/r)^{1/(2\gamma)}\right\rfloor,\qquad
\delta_0=z_-^a(r/(4M))^{1/\gamma},\qquad
Z=z_+\left(1-\frac{\delta_0}{100 L}\right).$$

Each group has $r$ copies of $z_+$, then $r$ copies of its list of length $J$, then common padding in $[z_-,3/16]$ to give both coefficients initial value $F/2$. The lists use nodes $z_-+(Z-z_-)(1+\cos(i\pi/J))/2$ of even or odd index for $0\le i\le J$, counting endpoints once and interior nodes twice. Their moments agree for every power below $J$ by the equally spaced angle argument, and the specified fraction $r(J+1)/M$ tends to zero, so the padding exists. Swap the last two groups only. All rows after the first are initially fitted. The pooled layer weights and the largest $k$ initial values per group agree.

As the last two columns are identical, swapping these groups leaves all training predictions unchanged for all times by uniqueness of the residual equations. The last response difference vanishes through order $\mu=\lfloor(J-1-L)/a\rfloor$ at zero. The last argument $\zeta_n$ vanishes through at least order

$$\left(1+\lfloor(D_0-L)/a\rfloor\right)^{n-1}-1$$

by the recursion. Hence the two output functions agree on all inputs through derivative order at least

$$(1+\mu)\left(1+\lfloor(D_0-L)/a\rfloor\right)^{n-1}-1.$$

> [!notation]
> - $r$, $J$, $c_L$, $Z$, $\mu$ — replication count, cosine list length, fixed depth-dependent constant, largest list node and matched response order for the last pair. Here $D_0$ and $\delta_0$ denote the extrapolation degree and the denominator bound in the construction.

**The last pair still carries the prediction.** Let $V=1/(a z_+^a)$ and take terminal values. Each minus group has a maximum at $z_+$, so $\zeta_n<V$ and $\zeta_i-\psi\zeta_{i+1}<V$ for $i<n$. Inducting backwards gives $\zeta_i<V/(1-\psi)=6V/5$. Thus $v_{i,+}<7V/5$ for $i<n$. These plus groups have maximum at most $z_+/2$, so

$$A_{i,+}\le (3/16)^L(1-(7/5)2^{-a})^{-\gamma}\le (3/4)^L.$$

For $T_i=A_{i,+}+A_{i,-}$ interpolation gives

$$T_1=3\cdot6^{n-1},\qquad
T_{i+1}=F+\psi(T_i-2A_{i,+}).$$

In particular $3-2(3/4)^L\psi/(1-\psi)\le T_n\le3+F/(1-\psi)$, so $2.8<T_n<4$. Hence $\zeta_n>0$ and the copies of $z_+$ in the last pair give $1-a\zeta_n z_+^a\ge\delta_0$.

The terminal list estimate in [[A delayed training signal adds a logarithmic factor to the derivative order]] applies with this denominator bound. The contribution of one $Z$ is at least $0.98$ times that of one $z_+$ by the choice of $Z$. The contribution from all entries other than the $2r$ maxima and the $r$ copies of $Z$ is at most

$$E=2(3/8)^L+4z_+^L 2^\gamma \frac{rJ^{2\gamma}}M\le0.15$$

for sufficiently small fixed $c_L>0$. Here the first term bounds the common padding and the second uses the denominator lower bounds $i^2/(2J^2)$ for nodes of index $i\ge1$. The probe gap is at least $0.98(T_n-E)/3-E>1/2$, since only the even list includes $Z$ and the maxima cancel. This proves the lower bound. ∎

> [!notation]
> - $V$, $T_i$, $E$ — pole of the largest path, coefficient sum for pair $i$ and bound for the remaining contribution in the last pair.

## Remarks

The constants can depend on the chain length, and the first label grows with that length. The result describes the cost of width on each fixed design. No claim is made that all designs with $n$ examples obey this upper bound.
