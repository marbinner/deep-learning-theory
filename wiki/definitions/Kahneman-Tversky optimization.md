---
type: definition
kind: procedure
family: rl-algorithm
summary: "An alignment loss that maximizes a Kahneman-Tversky value of the implied reward of each output, relative to a KL reference point, from a binary signal of whether the output is desirable."
axis: algorithm
source: "[[ethayarajh2024kto]]"
locator: "Equation 8 and Section 4.1"
approach:
on-policy: false
value-function: false
world-model: false
trust-region: none
baseline: batch-mean
action-space: discrete
review: draft
---

**Kahneman-Tversky optimization** (KTO) is an objective for aligning a language model from human feedback in the form of a binary label for each output, saying whether it is desirable or undesirable, rather than a preference between two outputs. It minimizes the expected loss over a dataset of inputs and labelled outputs, where the loss on an example is the weight of the example less the value that the Kahneman-Tversky value function of prospect theory assigns to its implied reward relative to a reference point. With $\mathbb{P}_\theta(y \mid x)$ the probability that the model with parameters $\theta$ assigns to the output $y$ given the input $x$, and $\mathbb{P}_{\text{ref}}$ the same for the reference model, the implied reward of an example and the reference point of an input are

$$r_\theta(x,y) := \log \frac{\mathbb{P}_\theta(y \mid x)}{\mathbb{P}_{\text{ref}}(y \mid x)}, \qquad z_{\text{ref}}(x) := \operatorname{KL}\bigl( \mathbb{P}_\theta(\cdot \mid x) \,\Vert\, \mathbb{P}_{\text{ref}}(\cdot \mid x) \bigr),$$

the value of an example is

$$v(x,y) := \begin{cases} \kappa_{\mathrm{D}} \, \varsigma\bigl( \beta \, (r_\theta(x,y) - z_{\text{ref}}(x)) \bigr), & y \text{ desirable}, \\[2pt] \kappa_{\mathrm{U}} \, \varsigma\bigl( \beta \, (z_{\text{ref}}(x) - r_\theta(x,y)) \bigr), & y \text{ undesirable}, \end{cases}$$

and the objective is

$$\mathcal{L}_{\text{KTO}}(\theta) = \mathbb{E}_{(x,y) \sim \mathcal{D}} \bigl[ \kappa - v(x,y) \bigr],$$

where $\varsigma$ is the logistic function: a desirable output gains value as its implied reward rises above the reference point, and an undesirable one gains value as it falls below it, so that training pushes the first up and the second down. The value is half the weight at the reference point, and the contribution of an example to the parameter gradient of the loss tends to zero as its reference-adjusted implied reward tends to plus or minus infinity, provided that the gradient of the log-probability remains bounded (Proposition 4.1); an example that the current policy implies is too difficult or too easy to learn from is then effectively ignored. The weight $\kappa$ makes the loss non-negative; it is $\kappa_{\mathrm{D}}$ or $\kappa_{\mathrm{U}}$ according to the label. The reference point is not backpropagated through.

> [!notation]
> - $r_\theta(x,y)$ — the implied reward of the output $y$ for the input $x$: the log-ratio of the model's probability to the reference model's.
> - $z_{\text{ref}}(x)$ — the reference point of an input: the Kullback-Leibler divergence of the model's distribution of outputs from the reference model's. The source writes it `z_0`.
> - $v(x,y)$ — the value of an example: the Kahneman-Tversky value function applied to its implied reward less the reference point, weighted for a desirable or an undesirable output.
> - $\varsigma$ — the logistic function, which maps a real number to a number between zero and one. The source writes it `\sigma`.
> - $\beta$ — the risk-aversion hyperparameter: the greater it is, the faster the value saturates.
> - $\kappa$ — the weight of an example: $\kappa_{\mathrm{D}}$ if its output is desirable and $\kappa_{\mathrm{U}}$ if it is undesirable.
> - $\kappa_{\mathrm{D}}$, $\kappa_{\mathrm{U}}$ — the weights of desirable and undesirable examples, called the loss-aversion weights.

```quote
Where $\lambda_{y}$ denotes $\lambda_{D}(\lambda_{U})$ when $y$ is desirable(undesirable) respectively, the default KTO loss is:

$$L_{\text{KTO}}(\pi_{\theta},\pi_{\text{ref}})=\mathbb{E}_{x,y\sim D}[\lambda_{y}-v(x,y)]\\
$$

(8)

where

$$\begin{split}r_{\theta}(x,y)&=\log\frac{\pi_{\theta}(y|x)}{\pi_{\text{ref}}(y|x)}\\
z_{0}&=\text{KL}(\pi_{\theta}(y^{\prime}|x)\|\pi_{\text{ref}}(y^{\prime}|x))\\
v(x,y)&=\begin{cases}\lambda_{D}\sigma(\beta(r_{\theta}(x,y)-z_{0}))\ \text{if }y\sim y_{\text{desirable}}|x\\
\lambda_{U}\sigma(\beta(z_{0}-r_{\theta}(x,y)))\ \text{if }y\sim y_{\text{undesirable}}|x\\
\end{cases}\\
\end{split}$$

For more stable training, we do not backpropagate through $z_{0}$; it exists purely to control the loss saturation.
```

## Remarks

- The source writes the policy as `\pi_{\theta}` and the reference model as `\pi_{\text{ref}}`; this note writes them $\mathbb{P}_\theta(y \mid x)$ and $\mathbb{P}_{\text{ref}}(y \mid x)$, because $\pi$ is the wiki's circle constant. It writes the value function as `\sigma`, which the wiki keeps for a standard deviation, and the reference point as `z_0`, which the wiki keeps for a value at initialization; they are $\varsigma$ and $z_{\text{ref}}$ here. Its loss-aversion weights `\lambda_D` and `\lambda_U` are $\kappa_{\mathrm{D}}$ and $\kappa_{\mathrm{U}}$, because $\lambda$ is the wiki's strength of a penalty.
- In practice the source does not compute the reference point as a divergence over all outputs, which would need sampling from the model. It takes the mean, over a microbatch of size $B$, of the log-ratio of each input paired with the output of the next input in the batch, clamped at zero:

$$\hat z_{\text{ref}} = \max\Bigl( 0, \frac{1}{B} \sum_{i=1}^{B} \log \frac{\mathbb{P}_\theta(y_{i+1} \mid x_i)}{\mathbb{P}_{\text{ref}}(y_{i+1} \mid x_i)} \Bigr),$$

with the last input paired with the first output. The source calls this a biased estimate of the divergence and says that a microbatch of at least two examples is needed for it (Section 4.1 and Section 4.2). Where KTO is preceded by SFT on the same data that is used as desirable feedback, and the SFT model is the reference model, one can set the reference point to zero instead; the paper says that the estimate is necessary when KTO is not preceded by SFT, or when the SFT data is not a subset of the KTO data.
- The source replaces the power function of the Kahneman-Tversky value function with the logistic function for numerical stability, and notes that it is also concave in gains and convex in losses (Section 4.1); it says elsewhere that a value function need not have those two properties (Section 3.2). Table 2 reports that removing the reference point, or replacing the logistic value function with a concave one or with the identity, lowers the scores.
- The paper calls the loss a human-aware loss, in a family it defines by the value function of an implied reward less a reference point, and shows that [[Direct preference optimization]] and [[Proximal policy optimization|PPO-Clip]] are members of the same family (Definition 3.4 and Theorem 3.5). It argues that no member of the family is universally best (Section 6).
- The source's experiments convert preference data into binary feedback by treating the preferred output as desirable and the dispreferred one as undesirable, and it also reports runs that keep one output per input, which removes the pairing (Section 4.1 and Section 4.3).
