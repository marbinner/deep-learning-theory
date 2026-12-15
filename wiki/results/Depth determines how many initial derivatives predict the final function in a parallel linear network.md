---
type: result
summary: "In a depth-L linear network with parallel paths, the exact derivative order needed to predict the trained probe grows as a depth-dependent power of paths per observed extreme weight."
kind: theorem
rigor: proved
assumes: ["[[Balanced parallel linear paths on three input coordinates]]", "[[Two overlapping inputs with different labels and a coordinate probe]]", "[[Squared loss]]", "[[Gradient flow (definition)]]", "[[Infinite training time]]"]
models: ["[[Deep linear network]]", "[[Diagonal linear network]]"]
quantity: ["[[Derivative order for predicting an unseen output]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-15"
about: ["[[Predicting the learned function from early training]]", "[[Deep linear network]]", "[[Diagonal linear network]]"]
review: draft
---

How much of the initial learning trajectory determines which interpolating predictor is reached? In the following model the required derivative order grows as a power of the width. Its exponent depends on depth.

Take [[Balanced parallel linear paths on three input coordinates]] with $M$ paths per coordinate and [[Two overlapping inputs with different labels and a coordinate probe]]. Train by [[Gradient flow (definition)|gradient flow]] at speed $M$ on half the sum of the two [[Squared loss|squared errors]], taking the [[Infinite training time|limit in time]] at each finite width.

Let $Q_\varepsilon(L,M,k)$ be the [[Derivative order for predicting an unseen output]] on $x'$. As an extra observation give the $k$ largest initial path values in **each** group, with multiplicities, for $0\le k\le M$. In particular $k=0$ gives only the output function and its time derivatives. For every fixed depth $L\ge3$ and tolerance $0<\varepsilon<1/2$,

$$\boxed{\quad 1+Q_\varepsilon(L,M,k)
=\Theta_{L,\varepsilon}\left(\left(\frac{M}{k+1}\right)^{(L-2)/(2L)}\right).\quad}$$

The constants are uniform in $M,k$. For the lower bound one can require identical training predictions at **every** time. The same bounds hold if the complete multiset of initial weights in each layer, pooled across the three input groups, is given too. At $L=2$, $Q_\varepsilon=0$ even with no extra observation.

Thus with just the maximum per group, the exponent is $1/6$ at depth three and $1/4$ at depth four. At any fixed depth greater than two, bounded derivative order as width grows requires and suffices that the number of largest path values given per group be at least a fixed positive fraction of group size, eventually. This is a worst-case statement for exact observations in this family.

> [!notation]
> - $Q_\varepsilon$ — least order for the specified depth, paths per group and number of largest values observed per group.
> - $\varepsilon$, $q$, $h$ — tolerance, proposed derivative order and index for derivatives or polynomials.

```figure
id: initial-derivatives-and-depth
title: How far can the final probe predictions separate after matching *q* derivatives?
about: The two networks match the first *q* time derivatives and the largest weight per group. The curves show their final gap on the first coordinate. Use the pair in the lower bound with two copies of each list and list length one more than the highest matched power. Round the group size from 256 to 65,536,000 and solve for the common terminal integral.
x: paths per input (thousands) | 0.256 .. 65536 | log
y: final prediction gap | 0 .. 0.72
control: q | matched time derivatives *q* | 1 .. 26 step 1 | 14
let: size = max(256,floor(1000*x+0.5))
let: r = 2
rule: y = 0.5 | gap of one half
let: n3 = 4+1*q
let: g3 = 3/1
let: d3 = 0.125^1*(r/(2*size))^(1/g3)
let: z3 = 0.375*(1-d3/300)
let: w3 = root(v,d3,1,(2*(size-r*(n3+1))*0.125^3/(1-(1-v)*(0.125/0.375)^1)^g3+2*r*0.375^3/v^g3+r*sum(j,0,n3,(1+(j>0)*(j<n3))*(0.125+(z3-0.125)*(1+cos(j*pi/n3))/2)^3/(1-(1-v)*((0.125+(z3-0.125)*(1+cos(j*pi/n3))/2)/0.375)^1)^g3))/size-2)
series: depth 3 | if(x>=0.256,r/size*abs(sum(j,0,n3,(-1)^j*(1+(j>0)*(j<n3))*(0.125+(z3-0.125)*(1+cos(j*pi/n3))/2)^3/(1-(1-w3)*((0.125+(z3-0.125)*(1+cos(j*pi/n3))/2)/0.375)^1)^g3)),nan)
let: n4 = 5+2*q
let: g4 = 4/2
let: d4 = 0.125^2*(r/(2*size))^(1/g4)
let: z4 = 0.375*(1-d4/400)
let: w4 = root(v,d4,1,(2*(size-r*(n4+1))*0.125^4/(1-(1-v)*(0.125/0.375)^2)^g4+2*r*0.375^4/v^g4+r*sum(j,0,n4,(1+(j>0)*(j<n4))*(0.125+(z4-0.125)*(1+cos(j*pi/n4))/2)^4/(1-(1-v)*((0.125+(z4-0.125)*(1+cos(j*pi/n4))/2)/0.375)^2)^g4))/size-2)
series: depth 4 | if(x>=0.256,r/size*abs(sum(j,0,n4,(-1)^j*(1+(j>0)*(j<n4))*(0.125+(z4-0.125)*(1+cos(j*pi/n4))/2)^4/(1-(1-w4)*((0.125+(z4-0.125)*(1+cos(j*pi/n4))/2)/0.375)^2)^g4)),nan)
let: n6 = 7+4*q
let: g6 = 6/4
let: d6 = 0.125^4*(r/(2*size))^(1/g6)
let: z6 = 0.375*(1-d6/600)
let: w6 = root(v,d6,1,(2*(size-r*(n6+1))*0.125^6/(1-(1-v)*(0.125/0.375)^4)^g6+2*r*0.375^6/v^g6+r*sum(j,0,n6,(1+(j>0)*(j<n6))*(0.125+(z6-0.125)*(1+cos(j*pi/n6))/2)^6/(1-(1-v)*((0.125+(z6-0.125)*(1+cos(j*pi/n6))/2)/0.375)^4)^g6))/size-2)
series: depth 6 | if(x>=0.256,r/size*abs(sum(j,0,n6,(-1)^j*(1+(j>0)*(j<n6))*(0.125+(z6-0.125)*(1+cos(j*pi/n6))/2)^6/(1-(1-w6)*((0.125+(z6-0.125)*(1+cos(j*pi/n6))/2)/0.375)^4)^g6)),nan)
```

## Proof

By [[Two coupled residuals determine the moments seen in the initial derivatives]], both predictors interpolate. At depth two every coefficient in the first two groups is its initial value times $\exp(2s)$ at the common integrated residual $s$. Their sum must reach two, so the initial function already fixes the probe prediction.

For $L>2$ put $a=L-2$ and $\gamma=L/a$. At integrated residual $s$, the contribution of a path before division by $M$ is

$$g_s(z)^L=z^L(1-a s z^a)^{-\gamma}.$$

The final $s$ is positive and the first two coefficients sum to two there. We use the power sum characterization in the same result.

**A relative polynomial approximation.** For $0<\delta<1$ and fixed $0<\xi<1$, there is a polynomial $P$ of degree at most a constant depending only on $\gamma,\xi$ times $1/\sqrt\delta$ such that

$$|P(v)-v^{-\gamma}|\le\xi v^{-\gamma}\qquad(\delta\le v\le1).$$

Here are details to keep track of the absence of a logarithm in $\delta$. For $u\ge0$ approximate $1/(v+u)$ by

$$\frac{1}{v+u}\left(1-
\frac{T_h((1+\delta-2v)/(1-\delta))}
     {T_h((1+\delta+2u)/(1-\delta))}\right).$$

Here $T_h$ is the Chebyshev polynomial given by $T_h(\cos t)=\cos(ht)$. It is a polynomial of degree $h$ by the cosine recurrence, which also gives $T_h(\cosh t)=\cosh(ht)$. The numerator of the full fraction vanishes at $v=-u$, leaving a polynomial of degree at most $h-1$. Its relative error is at most $2\exp(-2h\sqrt\delta)$, since the inner numerator is at most one in absolute value and

$$\frac{1+\delta}{1-\delta}=\cosh\left(\log\frac{1+\sqrt\delta}{1-\sqrt\delta}\right),\qquad
\log\frac{1+\sqrt\delta}{1-\sqrt\delta}\ge2\sqrt\delta.$$

For a fractional exponent $0<\alpha<1$, substitution $u=vt$ gives

$$v^{-\alpha}=\frac{\int_0^\infty u^{-\alpha}/(v+u)\,\mathrm{d}u}
{\int_0^\infty t^{-\alpha}/(1+t)\,\mathrm{d}t}.$$

Replace the resolvent $1/(v+u)$ in the numerator by the preceding polynomial. The integrated relative error is bounded by the same number. The integral defines a polynomial of degree at most $h-1$ because one may interpolate at $h$ fixed distinct points in the interval and integrate the finite sum. At the nodes absolute convergence follows from the relative error bound. For the integer part of $\gamma$ multiply copies of the approximation at $u=0$. Include the fractional factor only if needed. Choosing each relative error small enough in terms of $\gamma,\xi$ controls the product error by $\xi$, with $h$ of order $1/\sqrt\delta$.

> [!notation]
> - $\gamma$ — exponent of the denominator in one path's contribution.
> - $\delta$, $\xi$, $P$ — lower endpoint, relative error tolerance and approximating polynomial.
> - $v$, $u$, $T_h$, $\alpha$ — polynomial argument, nonnegative shift, Chebyshev polynomial of degree $h$ and fractional exponent.

**Upper bound.** Take any two matched networks. Compare the first two coefficients at the **earlier** of their terminal integrals $s_{\star}$, so both sums are at most two. If $k=M$ there is nothing to bound. Otherwise remove the $k$ shared largest initial values from each group on both sides. Their contributions cancel at $s_{\star}$. Each remaining value $z$ has at least $k+1$ original entries at least as large in its own group, counting itself. Hence

$$\frac{k+1}{M} z^L(1-a s_{\star} z^a)^{-\gamma}\le2,\qquad
1-a s_{\star} z^a\ge z_-^a\left(\frac{k+1}{2M}\right)^{1/\gamma}=\delta.$$

Approximate at relative error $\xi=\varepsilon/16$ as above. Each average of $z^L P(1-a s_{\star} z^a)$ over the remaining terms, still divided by $M$, agrees across networks as soon as $q\ge\deg P$. It uses only the matched powers $L+ah$ with $0\le h\le q$, and the removed entries were identical. The sum of absolute coefficient differences over the two groups is at most $4\xi$, since the two true sums at $s_{\star}$ are each at most two. The network still to move increases both coefficients monotonically, with total increase at most $4\xi$ to reach two. Thus the final first-coordinate gap is at most $8\xi<\varepsilon$. The degree bound gives the desired upper bound.


**A pair with many matching derivatives.** Put $r=k+1$. It suffices to treat $M/r$ sufficiently large depending only on depth, since $1+Q_\varepsilon\ge1$ handles bounded $M/r$. Choose an integer $N>L$ with $r(N+1)\le M$. Let

$$\delta=z_-^a\left(\frac{r}{2M}\right)^{1/\gamma},\qquad
Z=z_+\left(1-\frac{\delta}{100 L}\right),\qquad
Z_j=z_-+(Z-z_-)\frac{1+\cos(j\pi/N)}{2},\qquad 0\le j\le N.$$

Give endpoints multiplicity one and interior points multiplicity two. The even and odd indices each give $N$ entries. The sums of any polynomial of degree less than $N$ agree between the two lists with these multiplicities. Indeed, the signed difference equals the alternating sum over $2N$ equally spaced angles $j\pi/N$ around a full circle. A polynomial in the cosine of degree less than $N$ is a linear combination of cosines of integer frequencies less than $N$ by the cosine recurrence. Multiplication by $(-1)^j=\cos(Nj\pi/N)$ sends these to frequencies strictly between zero and $2N$, whose sums vanish by the geometric series.

Form two groups. Each has $r$ copies of $z_+$, then $r$ copies of the whole even or the whole odd list respectively, then $M-r(N+1)$ copies of $z_-$. Put the even group first in one network and second in the other, swapping only the first two groups. Their largest $k$ entries match group by group, even the multiplicity of the maximum matches, and all pooled layer weights agree as multisets. They have matching derivatives through every order $q$ with $L+a q<N$.

**Probe separation.** The two networks have the same terminal integral $s_{\star}$ because their pooled first two groups agree. In fact the two residual equations coincide for all values of their arguments, with the same initial condition. By uniqueness their training predictions agree at every time. Write $\omega(z)=1-a s_{\star} z^a$. The $r$ common largest entries in each group give $\omega(z_+)\ge\delta$ by the total bound of two. Also

$$\omega(Z)\le \omega(z_+)+1-(Z/z_+)^a
\le \omega(z_+)\left(1+\frac{a}{100 L}\right).$$

Consequently

$$\frac{g_{s_{\star}}(Z)^L}{g_{s_{\star}}(z_+)^L}
\ge\left(1-\frac{\delta}{100 L}\right)^L
\left(1+\frac{a}{100 L}\right)^{-\gamma}
\ge (99/100)^2>0.98,$$

by the tangent line bounds at zero for the two powers and $a\gamma=L$.

Let $E$ be the total contribution to the sum of two from all entries except the $2r$ copies of $z_+$ and the $r$ copies of $Z$. A padding entry contributes before division by $M$ at most $(3/16)^L$, since $g_{s_{\star}}(z_-)\le z_-/(1-z_-/z_+)=3/16$. For $1\le j\le N$,

$$\omega(Z_j)\ge 1-Z_j/z_+
\ge \tfrac12\sin^2(j\pi/(2N))\ge\frac{j^2}{2N^2},$$

using $Z-z_-\ge z_+/2$ and the chord bound for sine. Each node occurs at most $2r$ times across both groups. Since $\sum_{j\ge1}j^{-2\gamma}\le2$ by integral comparison,

$$E\le 2(3/16)^L+4z_+^L\,2^\gamma\,\frac{rN^{2\gamma}}{M}.$$

Choose $N=\lfloor c_L(M/r)^{1/(2\gamma)}\rfloor$ with a sufficiently small constant $c_L>0$. Then $E\le1/10$, and both size conditions on $N$ hold for large $M/r$.

The common largest entries cancel in the difference of the groups. The $r$ copies of $Z$ occur only in the even group. The $3r$ entries excluded from $E$ contribute $2-E$ in total and each contributes at most $g_{s_{\star}}(z_+)^L/M$. Thus the even group's coefficient exceeds the odd group's by at least

$$0.98\,\frac{2-E}{3}-E>\frac12.$$

Swapping the groups gives this gap on the fixed probe. All orders through $\lfloor(N-1-L)/a\rfloor$ fail the tolerance. Since $1/(2\gamma)=(L-2)/(2L)$ this proves the lower bound. ∎

> [!notation]
> - $s_{\star}$ — earlier terminal integral, common to both networks in the lower bound.
> - $r$, $N$, $Z$ — replication count, list length and upper node. The indexed $Z_j$ is the node at angle $j\pi/N$.
> - $\omega$, $E$, $c_L$ — denominator as a function of initial path value, remaining contribution to the sum of two and depth-dependent constant.

## Remarks

**A finite example.** Set $L=4$, $M=65536$, $k=1$ and $N=9$ in the construction. Then $r=2$ and $\gamma=2$. The displayed bound gives $E\le2(3/16)^4+4(3/8)^4\,2^2\cdot2\cdot9^4/65536<0.066$. The initial functions, their first two time derivatives and the initial tangent kernels agree. Both runs interpolate $(2,3)$ and the final answers at the probe differ by more than $1/2$.

The lower bound uses repeated values and very close initial weights. It is not a statement about typical random starts or noisy derivative measurements. The two examples are nonorthogonal and the residual direction changes, but the first two path groups see the same scalar signal. [[How many initial derivatives determine the final prediction]] treats a different architecture, initialization and probe.
