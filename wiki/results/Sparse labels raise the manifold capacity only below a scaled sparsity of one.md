---
type: result
summary: "Sparse labels raise the manifold capacity only while the scaled sparsity is below one, through a universal function of the scaled sparsity and the Gaussian dimension."
rigor: heuristic
provenance: published
source: "[[chung2018classification]]"
locator: "Section VI.2, Eqs. (53) to (57)"
assumes: ["[[Random manifold directions and random balanced labels]]"]
independent-of: [initialization, objective, algorithm]
shows: []
quantity: ["[[Manifold capacity (definition)]]"]
uses: ["[[Object manifold]]", "[[Critical storage capacity]]"]
models: ["[[Perceptron]]"]
architectures: []
review: draft
---

For $ P $ [[Object manifold|object manifolds]] with imbalanced labels — a fraction $ \mathrm{f} $ of the manifolds positively labelled, the rest negatively, and a bias $ \mathrm{b} $ in the readout — under the conditions of [[Random manifold directions and random balanced labels]] with the labels no longer balanced, the [[Manifold capacity (definition)|manifold capacity]] at margin $ \kappa $ decomposes (Eq. (53) of [[chung2018classification]]) as

$$\alpha_{\mathrm{M}}^{-1}(\kappa, f, b) = f \, \alpha_{\mathrm{M}}^{-1}(\kappa + b) + (1 - f) \, \alpha_{\mathrm{M}}^{-1}(\kappa - b),$$

with the zero-bias capacity $ \alpha_{\mathrm{M}}(x) $ of the same manifolds, and the capacity with sparse labels is the maximum over the bias, $ \alpha_{\mathrm{M}}(\kappa, \mathrm{f}) = \max_{\mathrm{b}} \alpha_{\mathrm{M}}(\kappa, \mathrm{f}, \mathrm{b}) $ (Eq. (54)). In the small-radius regime $ R_{\mathrm{g}} < 1 $ the sparse capacity is equivalent to that of sparsely labelled random points at the effective margin $ R_{\mathrm{g}} \sqrt{D_{\mathrm{g}}} $ (Eq. (55)); for moderate sizes $ R_{\mathrm{g}} > 2 $ it is well approximated by that of sparsely labelled $ \ell_2 $ balls of the [[Manifold Gaussian radius (definition)|Gaussian radius]] and [[Manifold Gaussian dimension (definition)|Gaussian dimension]] (Eq. (56)); and in both regimes it depends on the radius and the sparsity only through the scaled sparsity $ \bar{\mathrm{f}} = \mathrm{f} (1 + R_{\mathrm{g}}^2) $ (Eq. (57)):

$$\alpha_{\mathrm{M}}^{-1} = \bar{\mathrm{f}} \bar{\mathrm{b}}^2 + \int_{\bar{\mathrm{b}}}^{\infty} \mathrm{d}t \, \chi_{D_{\mathrm{g}}}(t) (t - \bar{\mathrm{b}})^2 , \qquad \bar{\mathrm{f}} = \mathrm{f}(1 + R_{\mathrm{g}}^2) \lesssim 1 ,$$

where $ \bar{\mathrm{b}} = \mathrm{b} \sqrt{1 + R_{\mathrm{g}}^2} $ is the scaled bias and $ \chi_{D_{\mathrm{g}}} $ the $ D_{\mathrm{g}} $-dimensional chi density. Sparsity raises the capacity only while $ \bar{\mathrm{f}} \lesssim 1 $; when $ R_{\mathrm{g}} $ is large enough that $ \bar{\mathrm{f}} \gg 1 $, the capacity falls to $ 1/D $, not to $ 1/D_{\mathrm{g}} $ (Section VI.2 of the source).

```quote
We thus consider
inequality constraints of the form $y^{\mu}(\mathbf{w}\cdot\mathbf{x}^{\mu}-b)\geq\kappa$,
and define the bias-dependent capacity of general manifolds
with label sparsity $f$, margin $\kappa$ and bias $b$, as $\alpha_{\text{M}}(\kappa,f,b)$. [...]

$$\alpha_{\text{M}}^{-1}(\kappa,f,b)\equiv f\alpha_{\text{M}}^{-1}\left(\kappa+b\right)+(1-f)\alpha_{\text{M}}^{-1}\left(\kappa-b\right)$$ [...]

$$\alpha_{\text{M}}(f)\approx\alpha_{0}(f,\kappa=R_{\text{g}}\sqrt{D_{\text{g}}})$$

where $\alpha_{0}(\kappa,f)=\mbox{max}_{b}\alpha_{0}(\kappa,f,b)$ from the Gardner theory. [...]

$$\alpha_{\text{M}}(f)\approx\alpha_{\text{Ball}}(f,R_{\text{g}},D_{\text{g}})$$ [...]

where scaled sparsity is $\bar{f}=f(1+R_{\text{g}}^{2})\lesssim 1$. [...]
Note that if $f$ is sufficiently small, the gain in capacity due
to sparsity occurs even for large manifolds as long as $\bar{f}<1$.
```

> [!notation]
> - $\mathrm{f}$ — the sparsity of the labels: the fraction of positively labelled manifolds, $\mathrm{f} = \tfrac{1}{2}$ balanced; the source writes it `f`.
> - $\mathrm{b}$ — the bias of the readout, which acts as a positive contribution to the margin for the positively labelled population and a negative one for the negatively labelled population; the source writes it `b`.
> - $\bar{\mathrm{f}}$ — the scaled sparsity $\mathrm{f}(1 + R_{\mathrm{g}}^2)$, the quantity on which the sparse capacity depends in the scaling regime.
> - $\bar{\mathrm{b}}$ — the scaled bias $\mathrm{b} \sqrt{1 + R_{\mathrm{g}}^2}$.
> - $\chi_{D_{\mathrm{g}}}$ — the chi probability density in $ D_{\mathrm{g}} $ dimensions.

## Derivation

The bias enters the margin constraints as a shift of the margin for each population, giving the decomposition (53), which is the same form as the capacity of a mixture of manifolds (Eq. (52) of the source); the capacity with sparse labels is the maximum over the bias (54). In the small-radius regime the manifold extent is felt only through the effective margin $ R_{\mathrm{g}} \sqrt{D_{\mathrm{g}}} $, giving (55); for moderate sizes the dominant contribution to the inverse capacity comes from the minority class, $ \alpha_{\mathrm{Ball}}^{-1} \approx \mathrm{f} \, \mathrm{b}^2 $ for large $ \mathrm{b} $, and the optimal bias scales linearly with the radius, so the capacity depends on $ R $ and $ \mathrm{f} $ only through $ \bar{\mathrm{f}} = \mathrm{f} R^2 $, refined to $ \bar{\mathrm{f}} = \mathrm{f}(1 + R_{\mathrm{g}}^2) $ for a smoother cross-over (Eq. (57) and the paragraph before it). The large-radius regime $ \bar{\mathrm{f}} > 1 $ gives $ \alpha_{\mathrm{M}} \to 1/D $, since the bias no longer dominates and the detailed geometry enters.

## Remarks

- The sparsity is a separate condition from [[Random manifold directions and random balanced labels]], which assumes balanced labels; the capacity of Section VI.2 reduces to the balanced one at $ f = \tfrac{1}{2} $, where the bias is zero and the hyperplane passes through the origin.
- The result is a replica-symmetric calculation checked against numerical simulations of sparsely labelled $ \ell_2 $ balls (Appendix E of the source) and of general manifolds; the source states the small-radius and moderate-size regimes from its analysis of the ball capacity (Eq. (105) in the supplementary material).
- The interplay the source highlights is between sparsity and size: the gain from sparsity occurs for large manifolds as long as $ \bar{\mathrm{f}} < 1 $, and the spherical approximation in the sparse limit is not restricted to large dimensions, unlike the non-sparse one (Eq. (33) of the source).