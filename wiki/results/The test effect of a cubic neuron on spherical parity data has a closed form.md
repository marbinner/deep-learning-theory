---
type: result
rigor: proved
kind: lemma
assumes: ["[[Parity after a planar rotation with independent label noise]]", "[[Fixed finite width]]", "[[Two-layer network with an output scale]]", "[[Squared loss]]"]
independent-of: [initialization, algorithm]
quantity: ["[[Change in population loss from a neuron at fixed weights]]"]
uses: ["[[Change in population loss from a neuron at fixed weights]]"]
architectures: ["[[Multilayer perceptron]]"]
summary: Two cubic moments of a neuron and its inner products with the background give its exact gain on a rotated parity task.
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

Under [[Parity after a planar rotation with independent label noise|rotated parity]], take a bias-free two-layer network of finite width with cubic activation and scalar output. Let $\chi(x)=a(w^\top x)^3$ and $g=\sum_j \chi_j$ be the remaining neurons. For a second neuron $\chi'(x)=a'(v^\top x)^3$ write $s=w^\top v$. Set

$$M_1(\chi)=\frac{3a}{2\pi}w_1w_2w_3,\qquad
M_2(\chi)=\frac{3a}{4\pi}(w_1^2-w_2^2)w_3,$$

$$C(\chi,\chi')=\frac{aa's}{35}\left(2s^2+3\lVert w\rVert^2\lVert v\rVert^2\right),
\qquad A=\beta(\cos(2\gamma),\sin(2\gamma)).$$

With $M=(M_1,M_2)$, the [[Change in population loss from a neuron at fixed weights|gain]] is

$$\Delta(g,\chi)=A^\top M(\chi)-\sum_j C(\chi,\chi_j)-\tfrac12 C(\chi,\chi).$$

> [!notation]
> - $a$ — output weight, primed for the second neuron.
> - $v$, $s$ — the second input weight vector and its inner product with the first.
> - $M$, $C$ — pair of parity correlations and population inner product of two neurons.
> - $A$ — coefficients of the rotated label rule in the correlation formula.

## Proof

**Label term.** At angle zero the sign symmetries of the sphere kill every cubic monomial except the product of all three coordinates. Write $z=x_3$. At fixed height the radius is $\sqrt{1-z^2}$. The circle's arc element and the meridian's stretch cancel, giving probability element $\mathrm d\omega\,\mathrm dz/(4\pi)$. Thus

$$\mathbb E|x_1x_2x_3|
=\frac1{4\pi}\int_{-1}^1 |z|(1-z^2)\,\mathrm dz
\int_0^{2\pi}|\cos\omega\sin\omega|\,\mathrm d\omega=\frac1{4\pi}.$$

The mixed term has multiplicity six, giving $M_1$. Rotate the input and weight vector together through $\gamma$ in the first plane. Their inner product is unchanged. The product of the first two weight coordinates becomes

$$w_1w_2\cos(2\gamma)+\tfrac12(w_1^2-w_2^2)\sin(2\gamma).$$

Multiplying by the independent sign mean gives $\mathbb E[yh(x)]=A^\top M(\chi)$.

**Prediction terms.** The last coordinate is uniform on $[-1,1]$. Rotation therefore gives $\mathbb E[((w+u v)^\top x)^6]=\lVert w+u v\rVert^6/7$ for any scalar $u$. Compare coefficients of $u^3$. On the left this gives twenty times the mixed cubic moment. On the right it gives $(8s^3+12s\lVert w\rVert^2\lVert v\rVert^2)/7$. Multiplication by $aa'/20$ gives $C(\chi,\chi')$. Substitute both expectations into the gain. ∎

> [!notation]
> - $z$, $u$ — last input coordinate and scalar polynomial argument.

## Remarks

For random labels a nonzero first feature against zero background always hurts. Against a fitted background, a neuron can help even on random labels if it cancels enough of the existing prediction. The condition is $\sum_j C(\chi,\chi_j)<-C(\chi,\chi)/2$.
