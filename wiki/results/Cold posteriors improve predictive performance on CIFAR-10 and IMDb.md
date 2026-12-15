---
type: result
summary: For a ResNet-20 on CIFAR-10 and a CNN-LSTM on IMDb, posterior temperatures below one improve test accuracy and cross-entropy over the Bayesian posterior.
rigor: empirical
provenance: published
source: "[[wenzel2020how]]"
locator: "Sections 2.1 and 2.2"
assumes: ["[[CIFAR-10]]", "[[IMDb sentiment classification]]", "[[Data augmentation by random crops and horizontal flips]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Markov chain Monte Carlo]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]"]
review: draft
---

For a ResNet-20 trained on [[CIFAR-10]] with random crops and horizontal flips and a CNN-LSTM trained on [[IMDb sentiment classification]], the predictive performance of samples from a tempered posterior is better at a temperature below one than at the Bayesian posterior. On CIFAR-10 both test accuracy and test cross-entropy improve significantly for every temperature below one tenth, and the improvement persists down to a temperature of $10^{-4}$, where the tempered ensemble also beats a single SGD-trained model. On IMDb the optimal temperature lies between $0.01$ and $0.2$.

```quote
Figure 1 and 2 show the test accuracy and test cross-entropy of a Bayes prediction (3) for a ResNet-20 on the CIFAR-10 classification task.11
1

A similar plot is Figure 3 in (Baldock & Marzari, 2019) and another is in the appendix of (Zhang et al., 2020).
We can clearly see that both accuracy and cross-entropy are significantly improved for a temperature $T<1/10$ and that this trend is consistent.
Also, surprisingly this trend holds all the way to small $T=10^{-4}$: the test performance obtained from an ensemble of models at temperature $T=10^{-4}$ is superior to the one obtained from $T=1$ and better than the performance of a single model trained with SGD. In Appendix G we show that the uncertainty metrics Brier score (Brier, 1950) and expected calibration error (ECE) (Naeini et al., 2015) are also improved by cold posteriors.
[...]
CNN-LSTM on IMDB text classification.
Figure 3 shows the test accuracy and test cross-entropy of the tempered prediction (3) for a CNN-LSTM model on the IMDB sentiment classification task.
The optimal predictive performance is again achieved for a tempered posterior with a temperature range of approximately $0.01<T<0.2$.
```

## Method

The source uses the ResNet-20 architecture of its Appendix A.1 on CIFAR-10 with random left/right flips, zero-padding by four pixels and random cropping, a standard normal prior over all parameters, and stochastic gradient Markov chain Monte Carlo with a cyclical step-size schedule and layerwise preconditioning (Sections 2, 3 and Appendix A.1). For IMDb it uses a CNN-LSTM with a standard normal prior and the same sampling scheme, reporting error bars of one standard error over three runs (Section 2.1 and Appendix A.4). Test accuracy, test cross-entropy, Brier score and expected calibration error are evaluated for temperatures on and below one (Sections 2.1 and Appendix G).

## Remarks

- The source reports that the cold posterior also improves the Brier score and expected calibration error on CIFAR-10 (Appendix G).
- The ResNet-20 experiments use data augmentation; later work finds that removing it removes this instance of the effect ([[Turning off data augmentation removes the cold posterior effect in Wenzel's ResNet-20 CIFAR-10 experiments]]).
