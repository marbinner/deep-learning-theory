---
type: result
summary: In teacher-student experiments with random fully connected networks, four over the model-size exponent is close to the intrinsic dimension measured from the students' final hidden layer, for both cross-entropy and squared-error losses.
rigor: empirical
provenance: published
source: "[[sharma2020neural]]"
locator: "Section 3.1 and Figures 5 and 6"
assumes: ["[[Inputs uniform on a compact cube]]", "[[Teacher-student setup (definition)]]", "[[Squared loss]]", "[[Cross-entropy loss]]", "[[Adam]]", "[[The dataset is effectively infinite]]"]
unreported: [initialization]
uses: ["[[Power-law scaling of the test loss]]", "[[Intrinsic dimension (definition)]]"]
shows: ["[[Neural scaling laws]]"]
supports: ["[[The model-size scaling exponent is at least four over the intrinsic dimension of the data manifold]]"]
models: ["[[Teacher-student setup]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Theory of neural scaling laws]]"]
review: draft
---

In teacher-student experiments with random fully connected networks, the risk of the trained student falls as [[Power-law scaling of the test loss|a power law]] in the number $p$ of its parameters, and four over the exponent is close to the [[Intrinsic dimension (definition)|intrinsic dimension]] $d_{\mathrm{ID}}$ measured from the student's final hidden layer:

$$\frac{4}{\alpha} \approx d_{\mathrm{ID}},$$

for both the squared-error and the cross-entropy objective. The inverse exponent is also linear in the number of input features of the teacher, with a coefficient larger than four.

```quote
Next we measure the intrinsic dimension from the activations of the final hidden layer of each trained student. We use $12,000$ activation vectors for each ID measurement. In all cases we find that using more nearest neighbors, as discussed in section 2.3, does not change the result significantly. [...] We plot the relationship between $4/\alpha$ and either the number of features or the measured ID $d$. The result, along with linear fits, are shown in figure 6. For both the cross-entropy and MSE loss functions, $\frac{4}{\alpha}\approx d$.
```

## Method

The teachers are randomly initialized fully connected networks with shape $[20, 600, 600, 2]$ for the cross-entropy runs and $[20, 600, 600, 1]$ for the squared-error runs, with Gaussian weights whose standard deviation is one over the square root of the fan-in and biases set to zero; the input dimension is reduced to $k$ features by zeroing the others, for $k$ from $2$ to $19$. The students are fully connected networks with two to four hidden layers and varying widths, trained on fresh random inputs in $[-1/2, 1/2]^{k}$ at every step, so the dataset is effectively infinite. Training uses Adam with step-function learning-rate schedules, a batch size of $200$ for the squared-error runs and $1000$ then $4000$ for the cross-entropy runs, and learning rates from $0.01$ down to $0.001$ (Appendix A.2). For each $k$, ten students are trained and the nine with the lowest losses are kept. The exponent is fitted to $\log R$ against $\log p$ over the range in which the risk is a straight line (Appendix A.1). The intrinsic dimension is estimated from $12{,}000$ activation vectors of the final hidden layer of each trained student by the two-nearest-neighbour method, with the maximum-likelihood method and more neighbours used as checks (Sections 2.3 and Appendix C).

## Remarks

- The measured dimension is typically a little smaller than the number of input features of the teacher, and the paper attributes part of the gap to the teachers not producing fully generic functions; vetting the teachers raises the measured dimension and leaves the relation $\alpha \approx 4/d_{\mathrm{ID}}$ in place (Appendix A.3).
- The paper also reports the exponent for a product data manifold: with a target that is a sum of functions of separate blocks of inputs, four over the exponent is close to the largest dimension of a block rather than the sum of the dimensions (Section 3.2.1 and Figure 7).
- The observation is about the exponent of the model-size law, not the dataset-size law. The paper says that dataset-size exponents are often close to model-size exponents, but that it does not derive this (Section 5).
- The student's initialization is not reported.
