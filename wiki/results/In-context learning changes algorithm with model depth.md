---
type: result
summary: "The learning algorithm that a trained in-context learner matches depends on its depth, from one gradient step in one layer to ordinary least squares in eight or more."
rigor: empirical
provenance: published
source: "[[akyurek2023what]]"
locator: "Section 4.3 and Figure 3"
uses: ["[[Trained in-context learners match least squares and Bayes-optimal ridge regression]]"]
models: ["[[Linear regression]]"]
review: draft
---

Vary the depth of an in-context learner trained on noiseless linear regression prompts in 8 dimensions, with hidden size and number of heads chosen for each depth. The algorithm that best matches the learner changes with depth:

- one layer is best matched by a single step of gradient descent, although the fit is not good in absolute terms;
- two to four layers are best matched by ridge regression;
- eight layers or more are best matched by ordinary least squares.

A similar progression appears when the hidden size is varied in a 16-dimensional problem: the learner becomes close to a ridge-regression solution from 16 hidden units in 8 dimensions and from 32 hidden units in 16 dimensions.

```quote
When we vary the depth, learners occupy three distinct regimes: very shallow models (1L) are best approximated by a single step of gradient descent (though not well-approximated in an absolute sense). Slightly deeper models (2L-4L) are best approximated by ridge regression, while the deepest (+8L) models match OLS as observed in Fig. 3. Similar phase shift occurs when we vary hidden size in a 16D problem. Interestingly, we can read hidden size requirements to be close to ridge-regression-like solutions as $H\geq 16$ and $H\geq 32$ for 8D and 16D problems respectively
```

## Method

Empirical. [[akyurek2023what]] compare each trained learner with the candidate algorithms by the squared prediction difference, averaged over the underdetermined region of the problem (Section 4.1 and Figure 3).

## Remarks

- The paper calls the changes *algorithmic phase transitions*. The boundaries depend on the problem dimension and on the other hyperparameters, so they are not a fixed schedule in depth alone.
- The candidate algorithms are compared by their predictions, which are the paper's measure of a match; the paper notes that in-context learning "does not necessarily involve minimum-risk prediction", so a match in prediction is not a claim that the learner computes the matched algorithm.
