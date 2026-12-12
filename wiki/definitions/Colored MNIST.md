---
type: definition
kind: object
family: dataset
summary: A synthetic binary classification task built from MNIST in which each image is colored red or green by a coin whose bias toward the label differs between the training environments, making color a spurious feature.
axis: data
source: "[[arjovsky2019invariant]]"
locator: "Section 5.2"
modality: image
task: A binary label assigned to each MNIST image from the digit, which the color of the image correlates spuriously with; the direction of the color–label correlation is reversed in the test environment.
classes: 2
synthetic: yes
review: draft
---

**Colored MNIST** is a synthetic binary classification task derived from [[MNIST]], in which a preliminary label $\tilde{y}$ is assigned to each image by the digit, $\tilde{y} = 0$ for digits 0–4 and $\tilde{y} = 1$ for digits 5–9; the final label $y$ is obtained by flipping $\tilde{y}$ with probability $0.25$, and the image is colored red or green from a color id $z$, drawn by flipping $y$ with probability $\rho^e$, where $\rho^e$ is $0.2$ in the first training environment, $0.1$ in the second and $0.9$ in the test environment. The label is thereby more strongly correlated with the color than with the digit, so an algorithm that purely minimizes training error will tend to exploit the color; in the paper's experiment the ERM-trained model fails at test time, where the direction of the correlation is reversed.

> [!notation]
> - $\tilde{y}$ — the preliminary label of an image, assigned from the digit before the final label is obtained by flipping it.
> - $z$ — the color id of an image, drawn from the final label and fixing whether the image is red or green.
> - $\rho^e$ — the probability of flipping the label when drawing the color id in environment $e$; the source writes the flip probability as `p^{e}`, and this note writes $\rho^e$ because $p$ alone is the wiki's number of trainable parameters.
> - $e$ — the environment an example comes from: the first training environment, the second training environment or the test environment.

```quote
We validate IRM at learning nonlinear invariant predictors with a synthetic binary classification task derived from MNIST. The goal is to predict a binary label assigned to each image based on the digit. [...] Second, obtain the final label $y$ by flipping $\tilde{y}$ with probability 0.25. Third, sample the color id $z$ by flipping $y$ with probability $p^{e}$, where $p^{e}$ is 0.2 in the first environment, 0.1 in the second, and 0.9 in the test one. Finally, color the image red if $z=1$ or green if $z=0$.
```

## Remarks

- The task is derived from MNIST (Section 5.2), and the paper does not state the number of examples of each environment; the synthetic-data experiment of Section 5.1 draws 1000 samples per environment, which is a statement about that experiment, not about this task.
- An oracle that ignores color information by construction outperforms IRM only slightly (the source's Section 5.2); Table 1 lists this oracle as an "ERM, grayscale model", and Figure 5 shows an ERM-trained model that only sees grayscale images and is therefore perfectly invariant by construction.
