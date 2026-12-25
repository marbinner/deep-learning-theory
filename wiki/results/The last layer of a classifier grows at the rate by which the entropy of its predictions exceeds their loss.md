---
type: result
summary: "Under gradient flow with cross-entropy and no weight decay, the squared norm of the last layer grows at twice the excess of the mean entropy of the predictions over the loss. At rest this excess is the weight decay times the squared norm."
rigor: proved
kind: proposition
provenance: original
author: "Unpublished manuscript \"Seven laws of learning dynamics\"; proofs written out by Claude Opus 5.6"
date: "2026-12-25"
assumes: ["[[Cross-entropy loss]]", "[[Gradient flow (definition)]]", "[[Logits from a last weight matrix that is used nowhere else]]"]
uses: ["[[Weight decay (definition)]]", "[[Entropy of a random variable]]"]
about: ["[[Calibration]]", "[[Weight decay]]"]
independent-of: [data, target, initialization, regime]
review: draft
---

**Setting.** A classifier computes the logits $U\,h(x;\vartheta)$ with a last weight matrix $U$ and any features $h$, which have parameters $\vartheta$ of their own. The matrix $U$ is [[Logits from a last weight matrix that is used nowhere else|used nowhere else in the network]], so it is not also the token embedding. Its predictions are $q(x)=\operatorname{softmax}(U h(x;\vartheta))$. Over the training examples let $\mathcal{L}$ be the mean [[Cross-entropy loss|cross-entropy loss]], without any penalty, and $\mathcal{S}=-\mathbb{E}\sum_cq_c(x)\log q_c(x)$ the mean [[Entropy of a random variable|entropy]] of the predictions. The last layer has [[Weight decay (definition)|weight decay]] of strength $\lambda\ge0$.

**Proposition.**

1. *Gradient flow.* If $U$ follows [[Gradient flow (definition)|gradient flow]] with this weight decay, $\dot U_t=-\nabla_U\mathcal{L}-\lambda U_t$, then, however the features are trained at the same time,

$$\frac{\mathrm{d}}{\mathrm{d}t}\lVert U_t\rVert^2=2\,(\mathcal{S}_t-\mathcal{L}_t)-2\lambda\lVert U_t\rVert^2 .$$

2. *At rest.* Wherever the gradient in $U$ vanishes, weight decay included,

$$\mathcal{S}-\mathcal{L}=\lambda\lVert U\rVert^2 .$$

3. *Stochastic gradient descent with momentum.* Let $v_{k+1}=\beta v_k-g_k-\lambda U_k$ and $U_{k+1}=U_k+\eta v_{k+1}$ with $0\le\beta<1$, where $g_k$ is the gradient of the mean loss of batch $k$. Let $\mathcal{L}_k$ and $\mathcal{S}_k$ be the mean loss and entropy on this batch at step $k$. If the $U_k$ stay bounded, then the averages $\langle\cdot\rangle$ over the first $T$ steps satisfy, up to an error of the order $1/T$,

$$\langle\mathcal{S}-\mathcal{L}\rangle=\lambda\,\langle\lVert U\rVert^2\rangle-\frac{1+\beta}{2\eta}\,\langle\lVert U_{k+1}-U_k\rVert^2\rangle .$$

> [!notation]
> - $U$ — the weight matrix of the last layer. $U_t$ is that at time $t$, and $U_k$ that at step $k$.
> - $h$ — the features: what the network feeds to its last layer.
> - $\vartheta$ — the parameters of the features.
> - $\operatorname{softmax}$ — the function that turns logits into probabilities.
> - $c$ — a class.
> - $q$ — the predicted probabilities of the classes, and $q_c$ that of the class $c$.
> - $\mathcal{S}$ — the mean entropy of the predictions over the training examples. $\mathcal{S}_t$ is that at time $t$, and $\mathcal{S}_k$ that on the batch of step $k$.
> - $v_k$ — the velocity of the last layer at step $k$.
> - $\beta$ — the momentum parameter.
> - $g_k$ — the gradient of the loss of batch $k$ in the last layer.
> - $T$ — a number of steps.

## Proof

**One identity.** Take one example of class $y$ with the logits $z=Uh$ and $q=\operatorname{softmax}(z)$. Then $\log q_c=z_c-\log\sum_{c'}\mathrm{e}^{z_{c'}}$. The loss is $-\log q_y$ and the entropy $-\sum_cq_c\log q_c$. In their difference the logarithm of the sum cancels:

$$-\log q_y+\sum_cq_c\log q_c=\sum_cq_cz_c-z_y=\langle q-e_y,Uh\rangle ,$$

with the unit vector $e_y$ of the class $y$. The gradient of the loss in $U$ is $(q-e_y)h^\top$, and its inner product with $U$ is the same number. The mean over examples is

$$\langle U,\nabla_U\mathcal{L}\rangle=\mathcal{L}-\mathcal{S}.\tag{1}$$

**Parts 1 and 2.** Along the flow $\frac{\mathrm{d}}{\mathrm{d}t}\lVert U\rVert^2=2\langle U,-\nabla_U\mathcal{L}-\lambda U\rangle$, and at rest $\nabla_U\mathcal{L}=-\lambda U$. Insert (1).

**Part 3.** Let $\Delta_k=\eta v_k=U_k-U_{k-1}$. If the $U_k$ are bounded, so are the $\Delta_k$. Let $D$ be the average of $\lVert\Delta_{k+1}\rVert^2$. The average of $\lVert U_{k+1}\rVert^2-\lVert U_k\rVert^2=2\langle U_k,\Delta_{k+1}\rangle+\lVert\Delta_{k+1}\rVert^2$ is of the order $1/T$, so $\langle U_k,\Delta_{k+1}\rangle$ has the average $-\frac12D$, up to this order. In the same way $\langle U_k,\Delta_k\rangle=\langle U_{k-1},\Delta_k\rangle+\lVert\Delta_k\rVert^2$ has the average $\frac12D$. The inner product of $\Delta_{k+1}=\beta\Delta_k-\eta g_k-\eta\lambda U_k$ with $U_k$, averaged, is

$$-\tfrac12D=\tfrac12\beta D-\eta\,\langle\mathcal{L}-\mathcal{S}\rangle-\eta\lambda\,\langle\lVert U\rVert^2\rangle ,$$

by (1) for each batch. This is the claim. $\blacksquare$

> [!notation]
> - $z$ — the logits of one example, and $z_c$ that of the class $c$.
> - $e_y$ — the unit vector of the class $y$.
> - $\Delta_k$ — the change of the last layer that leads to $U_k$.
> - $D$ — the mean of its squared norm.

## Remarks

- **What it says about confidence.** The entropy of a prediction is the loss that the model itself expects from it. So $\mathcal{S}>\mathcal{L}$ means that on its training examples the model does better on average than it expects: it is not confident enough. In this state the loss alone makes the last layer grow, and with weight decay it grows only while the excess $\mathcal{S}-\mathcal{L}$ is larger than $\lambda\lVert U\rVert^2$. Weight decay therefore stops the growth early, and the network at rest is too cautious on its training data by exactly $\lambda\lVert U\rVert^2$. The steps of stochastic gradient descent enter part 3 with the opposite sign. If they are large enough, the predictions are too confident on the training batches in spite of the weight decay.
- **It is about the training data.** On new data the loss is usually higher than on the training data, and the same network can be too confident there.
- **One number for calibration.** By (1), $\mathcal{L}-\mathcal{S}$ is the derivative of the loss when all logits are multiplied by a common factor, at the factor one. Without weight decay, a network at rest is one that temperature scaling on its training data would leave as it is. It can still be miscalibrated in other ways.
- **Biases.** With a bias $b$ in the last layer the logits are $Uh+b$, and all parts hold for $\lVert U\rVert^2+\lVert b\rVert^2$, if the bias is trained in the same way as $U$, with the same learning rate, momentum and weight decay. If the bias has no weight decay, part 2 holds as it stands, with $\lVert U\rVert^2$ alone.
- **Where it comes from.** The proposition is the confidence law of *Seven laws of learning dynamics* (part of Law 3), an unpublished manuscript that was given to this wiki on 25 December 2026. It comes with proofs in Lean 4, which were not compiled here. The proof above was written for this page.
- **What was known.** The identity (1) for a network that is one softmax layer is Eq. (8) of [[lee2026optimizer]], who use it for the growth of the norm in online learning (Eq. (9)). That the entropy equals the loss at a stationary point, for any network whose last layer can be rescaled, is Eq. (6) of [[zucchet2026divergence]]. Part 3 is the first fluctuation-dissipation relation of [[yaida2019fluctuation]] (Section 2.1) for the weights of the last layer, with the identity inserted. For fixed features the last layer is multiclass logistic regression with a squared penalty, and part 2 is then the equality of the primal and the dual optimal value, $\mathcal{L}+\frac{\lambda}2\lVert U\rVert^2=\mathcal{S}-\frac{\lambda}2\lVert U\rVert^2$ ([[collins2008exponentiated]], Section 2.2). New in the manuscript, as far as we could find, are the statement along training with any features, the term of weight decay when the features are trained too, and what both say about confidence.
