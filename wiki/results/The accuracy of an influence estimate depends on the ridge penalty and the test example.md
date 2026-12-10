---
type: result
summary: On a small convolutional network on MNIST, the accuracy of an influence estimate depends on the ridge penalty and on the test example that is explained.
rigor: empirical
provenance: published
source: "[[basu2021influence]]"
locator: "Section 5.2, Figure 3"
assumes: ["[[MNIST]]", "[[Ridge penalty on the weights]]"]
unreported: [algorithm]
quantity: ["[[Influence function estimate of leave-one-out influence]]"]
architectures: ["[[Convolutional networks]]"]
review: draft
---

On a small [[Convolutional networks|convolutional network]] with 2,600 parameters trained on 10% of [[MNIST]], the [[Influence function estimate of leave-one-out influence|influence estimate]] is accurate on the training examples with the largest estimated influence when the objective carries a [[Ridge penalty on the weights|ridge penalty]] of strength 0.001, and poor across all test examples without it. With the penalty, the Spearman correlation with retraining is high on the top influential training examples and falls for training examples at the 30th percentile of the influence distribution; on the top influential training examples it ranges from 0.92 to 0.38 across test examples of the same network. The source also reports that the correlation falls when the strength of the penalty is above 0.01 in this network.

```quote
When trained with a weight-decay and evaluated based on the top influential points, we find that the correlation estimates are consistently significant (Fig. 3-(a)). [...] However, when the evaluation is done with the set of training samples at the $30^{th}$ percentile of the influence score distribution, the correlation estimates decrease significantly (Fig. 3-(b)). [...] without the weight-decay regularization, influence estimates in both cases are poor across all the test-points (Fig. 3-(a,b)). [...] when the network is trained with weight-decay and the influence estimates are computed for top influential training points, we notice that the Spearman correlation estimates range from 0.92 to 0.38 across different test-points and have a high variance.
```

## Method

The network is the small convolutional network of [[koh2017understanding]], trained on 10% of MNIST for 500,000 iterations to convergence, with a ridge penalty of 0.001 where one is used. The ground truth is retraining from the trained parameters for 30,000 iterations. Accuracy is the Pearson and Spearman correlation over two sets of training examples: the 100 with the largest estimated influence for a chosen test example, and 100 at the 30th percentile of the influence distribution. The test examples are those with high test loss. The 0.92-to-0.38 range is over the top influential training examples and the test examples, with the penalty.

## Remarks

- The source reports the same contrast between with and without the penalty for the separate Iris experiment, a depth-one, width-five feed-forward network, with 0.97 and 0.508 as its Spearman correlations, and attributes the effect there to a smaller gap in the first-order Taylor expansion: without the penalty the Hessian is singular, a damping term of 0.001 is added, and the estimated parameter changes deviate more from those obtained by retraining (Section 5.1). That experiment is not part of this statement.
- The source varies the random initialisation of this network and reports that the correlations are inconsistent across initialisations, with a low variance among them (Section 9.7, Figure 15).
- Neither the accuracy on the 30th percentile nor the range across test examples is a claim about every network: both are measured in this one architecture and dataset.