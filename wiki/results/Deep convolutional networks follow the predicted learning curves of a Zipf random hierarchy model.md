---
type: result
summary: "Deep convolutional networks trained on root classification of a Zipf random hierarchy model follow the predicted error formula and power-law decay, with the hierarchy setting the preasymptotic phase."
rigor: empirical
provenance: published
source: "[[cagnetta2025learning]]"
locator: "Section 4.3, Figures 2 and 3"
assumes: ["[[Random hierarchy model with Zipf-distributed production rules]]", "[[The production rules at the bottom level have a Zipf distribution]]", "[[Maximal update parametrization of a convolutional network]]", "[[Cross-entropy loss]]", "[[Stochastic gradient descent (definition)]]"]
shows: ["[[Power-law scaling of the test loss]]"]
models: ["[[Random hierarchy model]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Learning rare branches of a hierarchy]]"]
review: draft
---

Deep [[Convolutional networks|convolutional networks]] trained on root classification of a [[Random hierarchy model with Zipf-distributed production rules|Zipf random hierarchy model]] follow the learning curves predicted in [[The test error of a Zipf random hierarchy model counts the probability of the resolved rules|Eq. (7)]] and [[The test error of a Zipf random hierarchy model decays with the Zipf exponent|Eq. (8)]]: the measured test error agrees with Eq. (7), decays asymptotically as a power law with exponent $a/(1+a)$ after a preasymptotic phase of order $v q^{D-1}$, and the curves measured for different numbers of rules per symbol at fixed Zipf exponent ($a = 1$, Figure 3 right) collapse when the sample size is rescaled by $v q^{D-1}$. The source concludes that for classification the hierarchical structure controls the size of the preasymptotic phase whereas the Zipf distribution determines the asymptotic decay.

```quote
We confirm Eqs. (7) and (8) empirically by measuring the learning curves of deep CNNs trained on root classification of the RHM for i) varying Zipf exponent $a$ and ii) varying the number of production rules per symbol $m$. The results, shown in Fig. 2 and Fig. 3 left panels, respectively, display remarkable agreement with our predictions. Furthermore, the right panel of Fig. 2 shows that having Zipf-distributed production rules in the first instead of the last RHM layer leads to a similar learning curve. The right panel of Fig. 3, instead, highlights that the asymptotic scaling law $P^{-1/(1+a)}$ kicks in for $P\,{\gg}\,vm^{L-1}$—the sample complexity of a uniform RHM with $L-1$ layers. We conclude that, for classification, the hierarchical structure controls the size of the preasymptotic phase, whereas the Zipf distribution determines the asymptotic decay. Further empirical tests are presented in Appendix C.
```

## Method

The networks stack convolutional layers with filter size and stride $s$, ReLU activations, width 512 channels in every layer and the [[Maximal update parametrization of a convolutional network|maximal update parametrization]], with Gaussian initialization of zero mean and unit variance and the hidden layers and last layer rescaled as described there. They are trained by [[Stochastic gradient descent (definition)|stochastic gradient descent]] on the [[Cross-entropy loss|cross-entropy loss]] with learning rate equal to the number of channels, a cosine-annealing schedule that reduces the learning rate by a factor of ten over $3\times 10^4$ epochs, and a batch size chosen as the smallest that reaches a training cross-entropy of $10^{-2}$. A validation set of size $2^{21}$ selects the best model along training. The measurements use $s = 2$: Figure 2 varies the Zipf exponent $a$ at $v = q = 25$ (left) and places the Zipf-distributed production rules on another layer at $v = q = 100$ (right), while Figure 3 varies the number of rules per symbol at fixed $a = 1$ with $v = q \in \{31, 42, 56, 74\}$. Results are averaged over $10$ independent instances of the model and initialization for $q \le 20$ and $3$ instances for $q > 20$ (Section 4.3 and Appendix A.1).

## Remarks

- The source writes `P` for the number of examples, `m` for the number of rules per symbol, `L` for the depth, `H` for the width and `a` for the Zipf exponent; this note writes $n$, $q$, $D$, the width and $a$.
- The source also reports that placing the Zipf-distributed production rules on the first instead of the last layer gives a similar learning curve (Figure 2, right panel), and that additional tests with depth $D = 3$ are in Appendix C.
- The statement is an observation on the trained convolutional networks at the sizes of the experiments; it does not prove the error formulas for an arbitrary architecture or optimizer.
- The quote's asymptotic exponent is written $1/(1+a)$ in the source at that sentence; the exponent derived in Eq. (8) and plotted in Figures 2 and 3 is $a/(1+a)$.
