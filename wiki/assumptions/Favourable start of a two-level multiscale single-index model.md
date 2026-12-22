---
type: assumption
summary: Both initial overlaps of a two-level student are positive and of the order of the inverse square root of the patch size, and the upper filters of student and target are uniform on the sphere.
axis: [initialization, target]
source: "[[dai2026multiscale]]"
locator: "Appendix B, (A4) and Remark B.2"
models: ["[[Multiscale single-index model]]"]
review: draft
---

The target is a [[Multiscale single-index model (definition)|multiscale single-index model]] with two levels, trained by a [[Student with the levels and activations of a multiscale single-index target|student of the same form]]. The student's upper filter $w^{(2)}_0$ and the planted upper filter $u^{(2)}$ are independent uniform draws from the unit sphere, and the two initial overlaps are positive and of the size that a random draw gives:

$$c_1\, s^{-1/2} \le \rho_{l,0} \le c_2\, s^{-1/2}, \qquad l = 1, 2,$$

for constants $0 < c_1 < c_2$ that do not depend on the patch size $s$. When the student starts uniformly on the spheres, this happens with a probability of at least some $p_0 > 0$ that does not depend on $s$.

> [!notation]
> - $c_1$, $c_2$ — the constants between which the initial overlaps lie, in units of $s^{-1/2}$.
> - $p_0$ — a lower bound on the probability that a uniform start is favourable; it does not depend on the patch size.

```quote
The initial second layer student parameter and the teacher parameter are uniformly sampled from the unit sphere: $\theta_{0},\theta^{*}\sim\text{Unif}(\mathbb{S}^{d-1})$ and set the initial overlap to be of the order $d^{-1/2}$ [...]

By standard concentration of the uniform measure (e.g. [4]), the event $\mathcal{E}_{\rm ov}$ in (A4) will happen with probability at least $p_{0}>0$ independent of $d$ for the uniform initialization.
```

## Remarks

- The probability $p_0$ is at most one quarter, because each of two independent uniform starts has a positive overlap with probability one half.
- The filters of the first level enter through their overlap only. The source needs the upper filters to be spread over their coordinates, because the upper level reads inputs that are not Gaussian.
- The favourable event of the source also asks that the largest entries of the two upper filters are of the usual size, which holds with probability tending to one for uniform draws (Lemma C.1).
