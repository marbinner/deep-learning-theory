---
type: result
summary: In the experiments of Lee and coauthors, the predictive variance of the neural network Gaussian process is highly correlated with the realized squared error of its prediction on test points.
rigor: empirical
provenance: published
source: "[[lee2018deep]]"
locator: "Section 3.1 and Figure 3"
uses: ["[[Neural network Gaussian process (definition)]]"]
review: draft
---

In the experiments of [[lee2018deep]], the predictive variance that the [[Neural network Gaussian process (definition)|neural network Gaussian process]] assigns to a test point is highly correlated with the realized squared error of its prediction at that point.

```quote
In our experiments, we observe that the NNGP uncertainty estimate is highly correlated with prediction error (Figure 3).

Figure 3: The Bayesian nature of NNGP allows it to assign a prediction uncertainty to each test point. This prediction uncertainty is highly correlated with the empirical error on test points. The $x-$axis shows the predicted MSE for test points, while the $y-$axis shows the realized MSE. To allow comparison of mean squared error, each plotted point is an average over 100 test points, binned by predicted MSE.
```

## Method

The Gaussian process has depth $3$ and variances $\sigma_w^2 = 2.0$ and $\sigma_b^2 = 0.2$. Test points are grouped into bins by their predicted mean squared error, each bin is averaged over 100 test points, and the predicted mean squared error is plotted against the realized mean squared error. The paper reports the same comparison for a smaller training set in Appendix E.

## Remarks

The correlation is a property of the posterior variance of the Gaussian process in these experiments. The paper reports a correlation with the error, not a calibration of the variance.