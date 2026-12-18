---
type: result
summary: "On the Binary Features dataset, a five-layer MLP prefers an easy linear feature before it matches a more predictive difficult XOR feature, which it uses less as the easy feature improves."
rigor: empirical
provenance: published
source: "[[hermann2020what]]"
locator: "Section 4.3, Figure 6"
assumes: ["[[Binary Features dataset with an easy linear feature and a difficult XOR feature]]", "[[Five-layer multilayer perceptron with leaky ReLU activations]]", "[[Cross-entropy loss]]", "[[Full-batch gradient descent with learning rate 0.001]]", "[[Sample size of the Binary Features experiment]]"]
architectures: ["[[Multilayer perceptron]]"]
unreported: [initialization]
about: ["[[Feature discovery under competition]]", "[[Simplicity bias]]", "[[Competition between a shortcut and a stable feature]]"]
shows: []
review: draft
---

On the [[Binary Features dataset with an easy linear feature and a difficult XOR feature]], the five-layer MLP of [[Five-layer multilayer perceptron with leaky ReLU activations]] trained with [[Cross-entropy loss]] by [[Full-batch gradient descent with learning rate 0.001]] on the samples of [[Sample size of the Binary Features experiment]] relies less on the difficult, more predictive XOR feature as the easy linear feature becomes more predictive. The switch happens before the two predictivities are equal: the source reports that the model prefers the easy feature at predictivity $0.8$ even though the harder feature has predictivity $0.9$.

```quote
The more reliable feature can be suppressed by a less reliable, but easier, one (Figure 6). When the easy feature had low predictivity, the model relied on the difficult feature (Figure 6, left panel). As the easier feature became more predictive, the model relied on it more, and less on the difficult feature. This switch happened before the predictivity of the features was matched; for example, the model preferred the easy feature when that feature’s predictivity was 0.8, despite the harder feature having greater predictivity (0.9).
```

## Method

The model is a five-layer MLP with layer sizes $256, 128, 64, 64$, leaky ReLU hidden activations and a sigmoid output, trained by full-batch gradient descent with learning rate $0.001$ on the cross-entropy loss for $256$ training examples and $5$ runs per condition. Feature reliance is tested on a dataset where the other feature is made unpredictive, and decodability is measured at the final hidden layer on $512$ examples. The easy feature's predictivity is swept from $0.5$ to $1$ while the difficult feature's is fixed at $0.9$.

## Remarks

The result is empirical and about the reliance measured in this experiment, not a theorem about arbitrary two-feature tasks. The source frames the preference as a trade-off between predictivity and ease of learning, measured by decodability from an untrained model; it also reports that single input units remain decodable while the nonlinear combination is harder to recover.

- On [[Competition between a shortcut and a stable feature]]: in the setting of this result — the [[Binary Features dataset with an easy linear feature and a difficult XOR feature]], a five-layer [[Multilayer perceptron|MLP]] trained by [[Cross-entropy loss]] and full-batch gradient descent — it shows one direction of the question: a five-layer MLP trained on 256 examples relies on the easy linear feature more, and on the more predictive difficult XOR feature less, as the easy feature's predictivity rises past 0.8 against the difficult feature's fixed 0.9, so the trained model does not always rely on the more predictive of the two features.
