---
type: result
summary: If fixed last-layer features have collapsed within each class and their means form a simplex ETF, then the squared-loss optimal classifier is proportional to the class means and agrees with the nearest class center.
rigor: proved
kind: theorem
provenance: published
source: "[[papyan2020prevalence]]"
locator: "Theorem 2"
assumes: ["[[Fixed last-layer features]]"]
uses: ["[[Simplex equiangular tight frame]]", "[[The four properties of neural collapse]]"]
review: draft
---

Assume [[Fixed last-layer features|fixed last-layer features]] and train the last-layer weights and bias by least squares, that is, with the mean squared error loss. Assume also that the features have reached the end state of the first two properties of [[The four properties of neural collapse|neural collapse]]: the within-class covariance vanishes, so every feature of a class equals its class mean, and the centred class means form a [[Simplex equiangular tight frame|simplex equiangular tight frame]]. Then the least-squares optimal classifier $W^{(L)}$ and bias $b^{(L)}$ satisfy

$$\frac{W^{(L)\top}}{\lVert W^{(L)}\rVert_{\mathrm{F}}} = \frac{\dot M}{\lVert \dot M\rVert_{\mathrm{F}}},$$

up to a positive scale, and for every feature $h$

$$\arg\max_c\left(\langle w_c,h\rangle + b^{(L)}_c\right) = \arg\min_c \lVert h - \mu_c \rVert .$$

## Proof

The source proves it as Theorem 2. When the within-class covariance vanishes, the total covariance of the features equals the between-class covariance, and the least-squares optimal classifier of the source's Proposition 1 reduces to the pseudoinverse of the centred class-mean matrix, $W^{(L)} = \dot M^{+}$. A simplex ETF has $C-1$ equal nonzero singular values, so $\dot M^{+} = \alpha \dot M^\top$ for a positive constant $\alpha$, which gives self-duality. Substituting this classifier into the decision rule and completing the square, using the equal norms of the class means, gives the nearest-class-center rule.

## Remarks

The theorem is conditional: it takes the collapse of within-class variability and the simplex ETF as hypotheses and derives the other two properties. It does not show that training produces those hypotheses. The source states a companion result, their Theorem 4, in which the least-squares classifier is replaced by the max-margin classifier of a linearly separable training set; the conclusion is the same.
