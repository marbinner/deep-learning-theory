---
type: result
summary: "The Gaussian dimension of a high-dimensional ellipsoid-one ball is twice the logarithm of its affine dimension, so a polytope in a high-dimensional space is classified like a point in a space of twice-log-many effective dimensions."
rigor: heuristic
provenance: published
source: "[[chung2018classification]]"
locator: "Section V.2, Eq. (49) and the paragraph after it"
assumes: ["[[Random manifold directions and random balanced labels]]"]
independent-of: [initialization, objective, algorithm]
shows: []
quantity: ["[[Manifold Gaussian dimension (definition)]]"]
uses: ["[[Object manifold]]", "[[Critical storage capacity]]"]
models: ["[[Perceptron]]"]
architectures: []
review: draft
---

For a $ D $-dimensional $ \ell_1 $ ball — the [[Object manifold|object manifold]] whose shape set is the unit ball of the $ \ell_1 $ norm, a convex polytope — of radius $ R $, under the conditions of [[Random manifold directions and random balanced labels]] and in the scaling regime $ R = O(D_{\mathrm{g}}^{-1/2}) $, the [[Manifold Gaussian dimension (definition)|Gaussian dimension]] is

$$D_{\mathrm{g}} = 2 \log D ,$$

and the [[Manifold Gaussian radius (definition)|Gaussian radius]] is $ R_{\mathrm{g}} = R $, since every point of the polytope has norm $ R $. The effective margin is $ \kappa_{\mathrm{g}} = R \sqrt{2 \log D} $, of order unity in the scaling regime, and the capacity is

$$\alpha_{\mathrm{M}} = \alpha_{0}\left( \frac{\kappa + R \sqrt{2 \log D}}{\sqrt{1 + R^{2}}} \right),$$

with $ \alpha_{0} $ the point capacity (Eq. (9) of the source). The Gaussian dimension is far below the affine dimension $ D $, and the source notes that the result is consistent with the Gaussian mean width of a $ D $-dimensional $ \ell_1 $ ball scaling with $ \sqrt{\log D} $ rather than with $ D $.

```quote
High-dimensional $\ell_{1}$ balls, scaling regime: In the
scaling regime, we have $\vec{v}\approx\vec{t}$. In this case, we
can write the solution for the subgradient as: [...]
(49)

In other words, $\tilde{s}(\vec{t})$ is a vertex of the polytope
corresponding to the component of $\vec{t}$ with the largest magnitude,
see Fig. 5(c). The components of $\vec{t}$
are i.i.d. Gaussian random variables, and for large $D$, its maximum
component, $t_{max},$ is concentrated around $\sqrt{2\log D}$. Hence,
$D_{\text{g}}=\langle(\hat{s}\cdot\vec{t})^{2}\rangle=\langle t_{max}^{2}\rangle=2\log D$
which is much smaller than $D$. This result is consistent with the
fact that the Gaussian mean width of a $D$-dimensional $\ell_{1}$
ball scales with $\sqrt{\log D}$ and not with $D$ [24].
Since all the points have norm $R$, we have $R_{\text{g}}=R$, and
the effective margin is then given by $\kappa_{\text{g}}=R\sqrt{2\log D}$
, which is order unity in the scaling regime. In this regime, the
capacity is given by simple relation $\alpha_{\text{M}}=\alpha_{0}\left(\left[\kappa+R\sqrt{2\log D}\right]/\sqrt{1+R^{2}}\right)$.
```

> [!notation]
> - $D_{\mathrm{g}}$ — the manifold Gaussian dimension of the shape, here $ 2 \log D $.

## Derivation

In the scaling regime the field $ \vec{v} $ of the solution is close to the Gaussian field $ \vec{t} $, and the subgradient of the $ \ell_1 $ ball at $ \vec{t} $ is the vertex of the polytope in the direction of the component of $ \vec{t} $ with the largest magnitude (Eq. (49) of the source): the anchor point $ \tilde{s}(\vec{t}) $ is $ -R \, \mathrm{sign}(t_i) $ for the coordinate $ i $ with the largest $ |t_i| $, and zero otherwise. The components of $ \vec{t} $ are i.i.d. Gaussian, so for large $ D $ the maximum component concentrates around $ \sqrt{2 \log D} $, and the Gaussian dimension $ D_{\mathrm{g}} = \langle (\hat{s} \cdot \vec{t})^2 \rangle = \langle t_{\max}^2 \rangle = 2 \log D $. The Gaussian radius is $ R $ because every vertex of the polytope has norm $ R $.

## Remarks

- The same logarithmic dimension appears for ring manifolds — smooth non-convex curves, such as orientation tuning curves (Section V.3 of the source) — and for the fitted ellipsoid of real ImageNet data, where the Gaussian dimension of the readout-layer representation of one class is of order fifteen against a nominal dimension of $ 1023 $ (Section V.1, Fig. 8).
- The result is about the Gaussian statistics of the shape, the anchor statistics in the scaling regime; for a radius of order one the anchor dimension grows from $ 2 \log D $ to $ D $ as the faces of the polytope enter the support (Fig. 9(c) of the source).
- The source checks the capacity formula against numerical maximum-margin simulations of $ \ell_1 $ balls with $ D = 100 $, $ N = 200 $, and finds the polytope capacity similar to that of an $ \ell_2 $ ball of radius $ R_{\mathrm{M}} $ and dimension $ D_{\mathrm{M}} $ (Section V.2, Fig. 9).