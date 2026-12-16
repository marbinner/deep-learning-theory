---
type: result
summary: "A high-dimensional object manifold is classified like an ellipsoid ball of its anchor radius and anchor dimension, with an effective margin that scales as the square root of the dimension."
rigor: heuristic
provenance: published
source: "[[chung2018classification]]"
locator: "Section IV.6, Eqs. (32), (33) and (34)"
assumes: ["[[Random manifold directions and random balanced labels]]"]
independent-of: [initialization, objective, algorithm]
shows: []
quantity: ["[[Manifold capacity (definition)]]"]
uses: ["[[Manifold anchor radius (definition)]]", "[[Manifold anchor dimension (definition)]]", "[[Critical storage capacity]]"]
models: ["[[Perceptron]]"]
architectures: []
review: draft
---

Under the conditions of [[Random manifold directions and random balanced labels]], for a high-dimensional [[Object manifold|object manifold]] — one whose [[Manifold anchor dimension (definition)|anchor dimension]] satisfies $ D_{\mathrm{M}} \gg 1 $, and the source finds $ D_{\mathrm{M}} \gtrsim 5 $ sufficient in practice — the [[Manifold capacity (definition)|manifold capacity]] of [[chung2018classification]] is, in the scaling regime of the manifold radius,

$$\alpha_{\mathrm{M}}(\kappa) \approx \alpha_{0}\left( \frac{\kappa + \kappa_{\mathrm{M}}}{\sqrt{1 + R_{\mathrm{M}}^{2}}} \right), \qquad \kappa_{\mathrm{M}} = R_{\mathrm{M}} \sqrt{D_{\mathrm{M}}},$$

with $ \alpha_{0} $ the point capacity (Eq. (9) of the source) and $ R_{\mathrm{M}} $ the [[Manifold anchor radius (definition)|anchor radius]]: the manifold is classified like a point at the effective margin $ (\kappa + R_{\mathrm{M}} \sqrt{D_{\mathrm{M}}})/\sqrt{1 + R_{\mathrm{M}}^{2}} $, the mean distance of the manifold from the margin plane scaled by the input norm. Equivalently, the capacity of a general high-dimensional manifold is well approximated by that of $ \ell_2 $ balls with dimension $ D_{\mathrm{M}} $ and radius $ R_{\mathrm{M}} $ (Eq. (33) of the source). For a finite capacity the radius must scale as $ R_{\mathrm{M}} = O(D_{\mathrm{M}}^{-1/2}) $; in that scaling regime the anchor geometry is replaced by the [[Manifold Gaussian radius (definition)|Gaussian radius]] and [[Manifold Gaussian dimension (definition)|Gaussian dimension]] of the shape, and the effective margin $ \kappa_{\mathrm{g}} = R_{\mathrm{g}} \sqrt{D_{\mathrm{g}}} $ is half the Gaussian mean width of the shape. Beyond the scaling regime, when the radius is not small,

$$\alpha_{\mathrm{M}} \approx \frac{1 + R_{\mathrm{M}}^{-2}}{D_{\mathrm{M}}},$$

and when the radius is large the anchor dimension tends to the affine dimension, $ D_{\mathrm{M}} \to D $, and the capacity tends to $ 1/D $: the readout must lie orthogonal to the manifold directions.

```quote
More specifically, we define high-dimensional
manifolds as manifolds where the manifold dimension is large, i.e.,
$D_{\text{M}}\gg 1$ (but still finite in the thermodynamic limit).
In practice we find that $D_{\text{M}}\gtrsim 5$ is sufficient. [...]
The two quantity, $\vec{t}\cdot\tilde{s}$,
that appears in the capacity, (20), can be approximated
as $-\vec{t}\cdot\tilde{s}\approx\kappa_{\text{M}}$ where we introduce
the effective manifold margin $\kappa_{\text{M}}=R_{\text{M}}\sqrt{D_{\text{M}}}$.

$$\alpha_{\text{M}}(\kappa)\approx\alpha_{0}\left(\frac{\kappa+\kappa_{\text{M}}}{\sqrt{1+R_{\text{M}}^{2}}}\right)$$ [...]

Scaling regime: Eq. (32) implies that
to obtain a finite capacity in the high-dimensional regime, the effective
margin $\kappa_{\text{M}}=R_{\text{M}}\sqrt{D_{\text{M}}}$ needs
to be of order unity which requires the radius to be small, scaling
for large $D_{\text{M}}$ as $R_{\text{M}}=O\left(D_{\text{M}}^{-\frac{1}{2}}\right)$. [...]
Notably, the margin
in this regime, $\kappa_{\text{g}}=R_{\text{g}}\sqrt{D_{\text{g}}}$,
is equal to half the Gaussian mean width of convex bodies,
$\kappa_{\text{g}}\approx\frac{1}{2}w(\mathcal{S})$ [24]. [...]
Beyond the scaling regime: When $R_{\text{g}}$ is not small,
the anchor geometry, $R_{\text{M}}$ and $D_{\text{M}}$, cannot be
adequately described by the Gaussian statistics, $R_{\text{g}}$ and
$D_{\text{g}}$. In this case, the manifold margin $\kappa_{\text{M}}=R_{\text{M}}\sqrt{D_{\text{M}}}$
is large and Eq. (32) reduces to :

$$\alpha_{\text{M}}\approx\frac{1+R_{\text{M}}^{-2}}{D_{\text{M}}}$$

(34)

[...]
Finally, when $R_{\text{M}}$ is large, fully supporting regimes with
$k\approx D$ contribute to the geometry, in which case, the manifold
anchor dimension approaches the affine dimension $D_{\text{M}}\rightarrow D$
and Eqs. (32) and (34)reduce
to $\alpha_{\text{M}}\approx\frac{1}{D}$, as expected.
```

> [!notation]
> - $\kappa_{\mathrm{M}}$ — the effective manifold margin: $ R_{\mathrm{M}} \sqrt{D_{\mathrm{M}}} $, the mean distance of the manifold from the margin plane in the high-dimensional regime.
> - $\alpha_{\mathrm{Ball}}(\kappa, R, D)$ — the capacity of $ \ell_2 $ balls of radius $ R $ and dimension $ D $, the manifold capacity of the spherical shape set (Eq. (33) of the source).

## Derivation

In the high-dimensional regime the mean-field equations of the source simplify by self-averaging: sums over the components of the field $ \vec{t} $ and of the anchor point $ \tilde{s} $ concentrate, and the overlap $ \vec{t} \cdot \tilde{s} $ is approximated by $ -\kappa_{\mathrm{M}} $ with $ \kappa_{\mathrm{M}} = R_{\mathrm{M}} \sqrt{D_{\mathrm{M}}} $ (Section IV.6 of the source). Substituting into the capacity (Eq. (20) of the source) gives Eq. (32); the same quantity written as the ball capacity gives Eq. (33), shown in Appendix B of the source. The scaling regime follows from requiring $ \kappa_{\mathrm{M}} $ of order unity, which forces $ R_{\mathrm{M}} = O(D_{\mathrm{M}}^{-1/2}) $; in that regime the anchor points are small and their statistics are Gaussian, so $ R_{\mathrm{M}}, D_{\mathrm{M}} $ are replaced by $ R_{\mathrm{g}}, D_{\mathrm{g}} $. The relation $ \kappa_{\mathrm{g}} \approx \frac{1}{2} w(\mathcal{S}) $ with the Gaussian mean width $ w(\mathcal{S}) $ is the source's, citing reference [24]. The large-radius limit $ \alpha_{\mathrm{M}} \approx (1 + R_{\mathrm{M}}^{-2})/D_{\mathrm{M}} $ uses $ \alpha_{0}(\kappa) \approx \kappa^{-2} $ for large margins.

## Remarks

- The approximation is not a theorem about every manifold: it is derived from the replica-symmetric mean-field equations and checked against numerical maximum-margin simulations on $ \ell_2 $ ellipsoids, $ \ell_1 $ balls and ring manifolds (Section V of the source); the source finds $ D_{\mathrm{M}} \gtrsim 5 $ sufficient in practice (Section IV.6 of the source).
- The effective-margin picture was already found for $ D $-dimensional balls in [[chung2016linear]]: for $ D \gg 1 $ and $ R \propto D^{-1/2} $ the ball capacity equals the point capacity at the effective margin $ \kappa + R\sqrt{D} $, and for larger $ R $ it vanishes as $ (1 + R^{-2})/D $. The anchor geometry generalizes it to arbitrary shapes through the anchor statistics.
- The three regimes of the capacity — point-like, scaling, subspace-like — are the content of the concept [[Manifold capacity]]: the capacity interpolates between the point capacity and $ 1/D $ as the manifold grows.