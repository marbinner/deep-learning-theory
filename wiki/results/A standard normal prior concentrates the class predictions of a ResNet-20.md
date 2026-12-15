---
type: result
summary: On CIFAR-10, parameter draws from a standard normal prior for a ResNet-20 give class distributions concentrated on the same few classes for all inputs.
rigor: empirical
provenance: published
source: "[[wenzel2020how]]"
locator: "Section 5.2, Figures 7 and 8"
assumes: ["[[CIFAR-10]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [algorithm]
review: draft
---

For the ResNet-20 on [[CIFAR-10]] with a standard normal prior over all parameters, parameter draws from the prior induce predictive class distributions that concentrate high probability on the same few classes for all inputs. Averaging these concentrated predictions over prior draws remains close to the uniform distribution, and the source concludes that the standard normal prior is a poor prior for this likelihood.

```quote
Prior Predictive Experiment:
for our ResNet-20 model we generate samples ${\bm{\theta}}^{(i)}\sim p({\bm{\theta}})=\mathcal{N}(0,I)$
and look at the induced predictive distribution
$\mathbb{E}_{x\sim p(x)}[p(y|x,{\bm{\theta}}^{(i)})]$ for each parameter sample, using the real CIFAR-10 training images.
From Figure 7 we see that typical prior draws produce concentrated class distributions, indicating that the $\mathcal{N}(0,I)$ distribution is a poor prior for the ResNet-20 likelihood.
From Figure 8 we can see that the average predictions obtained from such concentrated functions remain close to the uniform class distribution.
Taken together, from a subjective Bayesian view $p({\bm{\theta}})=\mathcal{N}(0,I)$ is a poor prior: typical functions produced by this prior place a high probability the same few classes for all $x$.
```

## Method

The source draws parameters from the standard normal prior, evaluates the predictive class distribution of each draw on the real CIFAR-10 training images, and averages over the input distribution. It reports the individual distributions in Figure 7 and their average over prior draws in Figure 8. The experiment uses the ResNet-20 architecture; the paper reports no posterior inference algorithm because the parameters are sampled directly from the prior.

## Remarks

- Appendix L reports a similar concentration for He-scaled priors and for He-scaled priors with a very small bias prior.
