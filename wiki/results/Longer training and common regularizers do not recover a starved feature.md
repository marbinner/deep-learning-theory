---
type: result
summary: "On the two-moon task with a linearly separable shift, training longer or using weight decay, dropout, batch normalization, Adam, another architecture or another coordinate system does not make the network learn the starved second feature."
rigor: empirical
provenance: published
source: "[[pezeshki2021gradient]]"
locator: "Section 2 and Appendix B.2"
assumes: ["[[Two-moon classification task with a linearly separable shift]]", "[[Cross-entropy loss]]", "[[Full-batch gradient descent with learning rate 0.01 and momentum 0.9]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization, target]
about: ["[[Late discovery of a weak feature]]", "[[Feature discovery under competition]]"]
shows: ["[[Gradient starvation]]"]
review: draft
---

Consider the two-moon classification task of [[Two-moon classification task with a linearly separable shift]], a [[Multilayer perceptron|two-layer rectifier network]] with 500 hidden units trained with the [[Cross-entropy loss|cross-entropy loss]] by [[Full-batch gradient descent with learning rate 0.01 and momentum 0.9|full-batch gradient descent with learning rate $10^{-2}$ and momentum $0.9$ for ten thousand iterations]]. When the training points are shifted so that the two classes are linearly separable by a small margin, the network drives the loss to a negligible value by discriminating along the horizontal axis alone and ignores the vertical one, which the source calls gradient starvation. Training longer or using different regularizers — weight decay, dropout, batch normalization — or changing the optimization algorithm to Adam, the network architecture or the coordinate system, does not encourage the network to learn the curved boundary that uses both axes: in the runs the source shows, none of these recovers the starved feature.

```quote
We observe that training longer or using different regularizers, including weight decay (Krogh and Hertz,, 1992), dropout (Srivastava et al.,, 2014), batch normalization (Ioffe and Szegedy,, 2015), as well as changing the optimization algorithm to Adam (Kingma and Ba,, 2014) or changing the network architecture or the coordinate system, do not encourage the network to learn a curved decision boundary. (See App. B for more details.)
[...]
The small margin between the two classes allows the network to achieve a negligible loss by only learning to discriminate along the horizontal axis. However, both axes are relevant for the data distribution, and the only reason why the second dimension is not picked up is the fact that the training data allows the learning to explain the labels with only one feature, overlooking the other.
```

## Remarks

- The finding is empirical and concerns the two-moon task of the source (Figure 1 and Appendix B.2, Figure 7): the runs are averaged over ten runs in which the datapoints and the model initialization parameters are sampled randomly (Figure 7 caption), so the result assumes a random initialization; the distribution it is drawn from is not reported.
- The source states no theorem about training duration or about the regularizers it tries; this result reports what its experiments find, in the source's terms.
- The source does not report how the labels of the two-moon task arise beyond the two arrangements of the training points, so the target part of the setup is left unreported.
- The source reports that more training and the remedies it tries do not recover the second feature on this task; it frames no question about a gradient signal after the fit, and this result answers none.