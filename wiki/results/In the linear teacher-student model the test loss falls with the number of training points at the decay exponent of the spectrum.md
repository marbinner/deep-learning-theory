---
type: result
summary: "In the linear teacher-student model with power-law feature variances, the test loss of the least-norm fit falls with the number of training points at the decay exponent of the spectrum, to within 5 percent."
rigor: empirical
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
experiment: resolution-limited-dataset-exponent
assumes: ["[[Feature second moments with power-law eigenvalues]]", "[[Teacher weights drawn with equal variances and averaged over]]", "[[Linear regression (definition)]]", "[[Zero initialization]]", "[[Minimum-norm least squares estimator]]", "[[The dataset is far smaller than the student]]"]
supports: ["[[The kernel spectrum sets the resolution-limited exponent]]"]
uses: ["[[Resolution-limited scaling]]"]
shows: ["[[Power-law scaling of the test loss]]"]
about: ["[[Predicting scaling exponents from data]]", "[[Neural scaling laws]]"]
review: draft
---

Take the linear teacher-student model of [[bahri2024explaining]], with a student that uses every teacher feature, so that [[The dataset is far smaller than the student|the dataset is far smaller than the student]]. The features of an input are independent normal variables, the $i$-th with variance $\mu_i = i^{-(1+\beta)}$, for infinitely many features: [[Feature second moments with power-law eigenvalues|a power-law spectrum]]. [[Teacher weights drawn with equal variances and averaged over|The teacher's weights are independent with mean zero and equal variance, and the loss is averaged over them]]. The student is [[Linear regression (definition)|linear in the features]] and is fit on $n$ training points by [[Minimum-norm least squares estimator|least squares of least norm]]. That is where gradient descent on the squared loss converges from [[Zero initialization|zero]]. Averaged over the teacher, the test loss falls with $n$ as a power whose exponent is the decay exponent $\beta$ of the spectrum, to within $5$ percent. Measured from $n = 20$ to $160$, the exponent is $0.500$ for $\beta = 0.5$, $1.00$ for $\beta = 1$ and $2.01$ for $\beta = 2$.

> [!notation]
> - $\mu_i$ — the eigenvalues of the covariance of the features, in decreasing order.
> - $\beta$ — the exponent of the power-law decay of the kernel spectrum.

## Method

The experiment is `resolution-limited-dataset-exponent`, and its findings are the three exponents.

Averaged over the teacher's weights, the test loss of the least-norm fit is proportional to the sum over the features of $\mu_i$ times the share of the direction of feature $i$ that lies outside the span of the training points in feature space. This is the source's Equation (5) with the eigenvectors of a diagonal covariance. It is computed exactly from the Gram matrix of the points, by a Cholesky factorization.

The first $2000$ features are drawn. The others have so many features of such small variance that their Gram matrix concentrates at its mean: the sum of their variances times the identity. That mean is added to the Gram matrix, and their own share of the loss is computed from it in the same way. The sums over them are taken by the midpoint rule.

For each $\beta$, four sets of $160$ points are drawn. The loss, as a share of its value with no data, is averaged over the four sets for the first $20$, $40$, $80$ and $160$ points of each. The exponent is the slope of the least-squares line through the logarithms of the mean losses against those of $n$, with its sign changed.

## Remarks

- This checks in its own model the heuristic of [[The kernel spectrum sets the resolution-limited exponent]], which the source derives by replica methods. The source's Equation (6) gives the exponent at large $\beta$, where the eigenvectors of the sample covariance are close to those of the population. The measurement agrees with $\beta$ at $\beta = 0.5$ as well.
- The tail matters. With only the first $2000$ features and no tail, the measured exponent at $\beta = 0.5$ is $0.59$. As the number of points nears the number of features, a model with finitely many features is learned faster than a power law. This was measured while the experiment was built, and the experiment does not keep it.
- The source states that the loss against the number of features, with unlimited data, is the same computation with the roles of the features and the points exchanged. The experiment measures the side of the points only.
- The model's spectrum is given. That a smooth kernel on a manifold of dimension $d$ has a spectrum that decays at least like $i^{-(1+t/d)}$ is the separate step of [[A smooth kernel on a d-dimensional manifold has a spectrum bounded above the power 1 plus t over d]], which this experiment does not test.
