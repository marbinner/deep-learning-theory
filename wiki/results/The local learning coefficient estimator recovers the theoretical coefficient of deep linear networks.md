---
type: result
summary: On deep linear networks from a thousand to a hundred million parameters, the estimated local learning coefficient agrees with the theoretical one, at the true parameter and at a trained minimum.
rigor: empirical
provenance: published
source: "[[lau2024local]]"
locator: "Section 5.1 and Figure 3, Appendix J"
assumes: ["[[Deep linear network (definition)]]", "[[Squared loss]]", "[[Noiseless linear target]]", "[[Inputs uniform on a hypercube]]", "[[Stochastic gradient descent with momentum]]", "[[Independent standard Gaussian entries of the weight matrices]]"]
unreported: []
uses: ["[[Local learning coefficient estimator (definition)]]", "[[Learning coefficient (definition)]]"]
quantity: ["[[Local learning coefficient (definition)]]"]
models: ["[[Deep linear network]]"]
about: ["[[Local learning coefficient]]", "[[Deep linear network]]"]
review: draft
---

Let a [[Deep linear network (definition)|deep linear network]] with several hidden layers be the model and the true data-generating network, with the [[Squared loss|squared loss]]. Draw training inputs $x_1, \dots, x_n$ independently from a hypercube ([[Inputs uniform on a hypercube]]) and set the labels to the values of the true network, $y_i = f(x_i; \theta^\star)$ ([[Noiseless linear target]]). Estimate the [[Local learning coefficient (definition)|local learning coefficient]] with the [[Local learning coefficient estimator (definition)|estimator]]: at the true parameter $\theta^\star$, and at a minimum reached by [[Stochastic gradient descent with momentum|stochastic gradient descent with momentum]]. Compare each estimate with the [[Learning coefficient (definition)|learning coefficient]] of the network, which is known in closed form for a deep linear network.

Over networks from $10^3$ to $10^8$ parameters, with $n$ of $10^5$ or $10^6$ samples, the estimates follow the theoretical coefficient at both points, and the paper reports that the accuracy is maintained up to a hundred million parameters. The paper reports the comparison as figures of the estimates against the theoretical values and of the relative error, not as a numeric bound.

```quote
The results are summarized in Figure 3. Our LLC estimator is able to accurately estimate the learning coefficient in DLNs up to 100M parameters. We further show that accuracy is maintained even if (as is typical in practice) one does not evaluate the LLC at a local minimum of the population loss, but is instead forced to use SGD to first find a local minimum $\hat{w}_{n}^{*}$. Further experimental details and results for this section are detailed in Appendix J. Overall it is quite remarkable that our LLC estimator, after the series of engineering steps described in Section 4, maintains such high levels of accuracy.
```

## Method

For each target order of magnitude, the number of hidden layers is drawn uniformly from a range and each layer size, including the input dimension, from another: $2$ to $5$ layers of $5$ to $50$ units for $10^3$ parameters, $2$ to $10$ layers of $5$ to $100$ for $10^4$, $2$ to $10$ layers of $50$ to $500$ for $10^5$, $5$ to $20$ layers of $100$ to $1{,}000$ for $10^6$, $2$ to $20$ layers of $500$ to $2{,}000$ for $10^7$, and $2$ to $40$ layers of $500$ to $3{,}000$ for $10^8$ (Table 1). Each weight matrix has independent standard normal entries, and with probability one half each true weight matrix is modified to have a random rank between zero and the smallest of its two dimensions. The training set is synthetic: every input coordinate is drawn uniformly from $[-10, 10]$ and the label is the output of the true network, with no noise added. The sample size is $10^5$ for the two smallest sizes and $10^6$ for the others.

The estimator is computed from stochastic-gradient Langevin dynamics with a batch of $500$, a localization scale $\gamma = 1$, and the last ten percent of each chain used after a burn-in of ninety percent. The step size is $5 \times 10^{-7}$ for the smallest two sizes, $1 \times 10^{-7}$ for $10^5$ parameters, $5 \times 10^{-8}$ for $10^6$, and $2 \times 10^{-8}$ for $10^7$ and $10^8$; chains are $10{,}000$ steps for the smallest two sizes and $50{,}000$ for the others. Between $54$ and $100$ networks are drawn at each size. For the estimates at a trained rather than a true parameter, the network is trained by stochastic gradient descent with momentum $0.9$ and learning rate $0.01$ for $50{,}000$ steps.

## Remarks

- The theoretical coefficient is the learning coefficient of the true network, that is, the minimum of the local learning coefficients at the global minima of the population loss. The estimates at a trained minimum are compared with the same value, which the paper treats as a check of the estimator; the paper states that it does not know whether all global minima of a deep linear network have the same local coefficient (Section 5.1, Appendix I).
- The estimator uses the sample twice, once to find the minimum and once in the expectation around it. The paper reports no adverse effect (Section 4.3).
- The numbers plotted are not tabulated in the text.
