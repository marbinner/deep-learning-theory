---
type: result
summary: Varying the minibatch size leaves a temperature below one optimal for ResNet-20 on CIFAR-10, with the best cross-entropy at batch size 32, and for CNN-LSTM on IMDb, with the best at batch size 16.
rigor: empirical
provenance: published
source: "[[wenzel2020how]]"
locator: "Section 4.3"
assumes: ["[[CIFAR-10]]", "[[IMDb sentiment classification]]", "[[Data augmentation by random crops and horizontal flips]]", "[[Centred Gaussian prior on the parameters]]", "[[Cross-entropy loss]]", "[[Stochastic gradient Markov chain Monte Carlo]]"]
shows: ["[[Cold posterior effect]]"]
architectures: ["[[Convolutional networks]]", "[[Recurrent networks]]"]
review: draft
---

Repeating the ResNet-20 CIFAR-10 experiment at minibatch sizes 32, 64, 128 and 256 leaves a temperature below one optimal for every batch size, with the best test cross-entropy at the smallest batch size, 32. The CNN-LSTM IMDb experiment also leaves a temperature below one optimal for every batch size, with the best test cross-entropy at its smallest batch size, 16.

```quote
Batchsize Experiment:
we repeat the original ResNet-20/CIFAR-10 experiment at different temperatures for batch sizes in $\{32,64,128,256\}$ and study the variation of the predictive performance as a function of batch size.
Figure 5 and Figure 6 show that while there is a small variation between different batch sizes $T<1$ remains optimal for all batch sizes.
Therefore minibatch noise alone cannot explain the observed poor performance at $T=1$.
```

## Method

The source repeats the CIFAR-10 ResNet-20 experiment at minibatch sizes 32, 64, 128 and 256 and the IMDb CNN-LSTM experiment at different minibatch sizes, plots test accuracy and test cross-entropy against temperature for each, and reports the best cross-entropy batch size for each model: 32 for the ResNet-20 and 16 for the CNN-LSTM (Section 4.3, Figures 5 and 6). The other settings are those of the main experiments: random crops and flips on CIFAR-10, standard normal prior, cross-entropy and stochastic gradient Markov chain Monte Carlo.

## Remarks

- The source notes that the smallest batch size has the largest gradient noise, and interprets the noise as an additional heat source, but says it does not study this further.
