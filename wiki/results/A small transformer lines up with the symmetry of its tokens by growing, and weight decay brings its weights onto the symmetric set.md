---
type: result
summary: "In a small transformer the part of the weights outside the set fixed by the symmetry of the tokens grows in training while its share falls from 87% to 2.5%, and with weight decay this part vanishes."
rigor: empirical
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
experiment: symmetry-alignment
assumes: ["[[Two pairs of distinct tokens and the first token of one of them]]", "[[Attention-only transformer with merged key-query matrices and fixed value maps]]", "[[Cross-entropy of the next token]]", "[[Independent Gaussian weights with a common scale]]", "[[Gradient flow (definition)]]", "[[Loss invariant under a group of orthogonal maps of the parameters]]"]
uses: ["[[Weight decay (definition)]]", "[[Stochastic gradient descent (definition)]]"]
supports: ["[[Small weights line up with a symmetric set if they grow along it, and the curvature across it decides whether they come closer]]", "[[The curvature across a symmetric set where training ends decides whether small starts end there or leave]]"]
architectures: ["[[Transformers]]"]
about: ["[[Symmetries of the loss landscape]]", "[[Specialization of attention heads]]", "[[Training dynamics of attention]]"]
review: draft
---

Train an [[Attention-only transformer with merged key-query matrices and fixed value maps|attention-only transformer]] of two layers with one head each on [[Two pairs of distinct tokens and the first token of one of them|recall in pairs of five tokens]], by [[Gradient flow (definition)|gradient flow]] on the exact cross-entropy. The loss is [[Loss invariant under a group of orthogonal maps of the parameters|unchanged when the weights are changed as if the tokens had other names]]. The symmetric set $\mathcal{I}$ of this group has 134 of the 549 dimensions. The start consists of [[Independent Gaussian weights with a common scale|independent Gaussian weights]] with the standard deviation $s$. Averages are root mean squares over six starts. In this simulation:

1. **The weights line up while they move away.** At time 200 the network has learned the task (a loss of about 0.04, from 1.61). The share $\lVert\theta_t^\perp\rVert/\lVert\theta_t\rVert$ of the weights outside $\mathcal{I}$ has fallen from 0.87 to 0.025 for $s=0.01$ and to 0.0025 for $s=0.001$. The distance $\lVert\theta_t^\perp\rVert$ to the set has grown, by a factor of 1.6 on average for both sizes, and by at least 1.29 in each of the 18 starts with $s=0.1$, $0.01$ and $0.001$. For $s=0.1$ the average share at the end is 0.34.
2. **The set repels along the whole path.** Along the flow from zero the smallest curvature of the loss across $\mathcal{I}$ is negative: $-0.035$ at the start, $-0.023$ at time 75 and $-0.0006$ at time 200.
3. **Weight decay brings the weights onto the set.** With the penalty $\frac\lambda2\lVert\theta\rVert^2$ and $\lambda=0.01$ the flow from zero ends at a point of $\mathcal{I}$ where the smallest curvature is $0.0064$ along the set and $0.0066$ across it. Two starts with $s=0.1$ end within $10^{-3}$ of this point, at a distance of less than $10^{-5}$ from $\mathcal{I}$.
4. **Batches keep the weights off the set.** [[Stochastic gradient descent (definition)|Stochastic gradient descent]] from zero with batches of eight sequences and without weight decay ends at a distance of 0.76 from $\mathcal{I}$ with the learning rate $\eta=0.4$, and at a distance that is 2.1 times smaller with $\eta=0.1$, after the same training time $\eta t=200$.
5. **Equal heads repel more.** With two heads in each layer and $s=0.001$ the distance to the token symmetry grows by a factor of 1.7 up to time 200. The distance from weights with two equal heads in the second layer grows by a factor of 9.

> [!notation]
> - $s$ — the standard deviation of the weights at the start.

## Method

The experiment `symmetry-alignment` runs with the checks of this repository. The first layer has one trained $10\times10$ matrix for the scores of queries and keys, the second a $20\times20$ matrix and the output map is $5\times40$, because each head writes a copy of what it reads into a space of its own. Token embeddings are centred one-hot vectors, so weights that only read or write the sum of all tokens have no effect. They are held at zero, which leaves $81+324+144=549$ dimensions. The part of a matrix in $\mathcal{I}$ is a multiple of the centred identity between tokens, zero between a token and a position, and everything between positions. A test of the repository compares it with the average over all 120 renamings. The gradient is computed exactly over all 240 sequences, and a test compares it with differences of the loss. The flow is integrated by a third-order method with an estimated error of at most $10^{-5}$ in every weight and step. The weight-decay runs last until time 2500. Curvatures are least eigenvalues by the method of Lanczos. The runs with batches are averaged over four seeds.

## Remarks

- **What it shows of the theorems.** The first two items are what [[Small weights line up with a symmetric set if they grow along it, and the curvature across it decides whether they come closer]] describes: the share is proportional to $s$, and the factor of the distance does not depend on it. The third is case (a) of [[The curvature across a symmetric set where training ends decides whether small starts end there or leave]]. The fourth is outside both theorems, which are about exact gradients. Its ratio is close to the 2 that one expects if the distance is proportional to $\sqrt\eta$.
- **How to read alignment in other experiments.** For [[A small transformer trained by SGD lines up with the invariant manifold and grows four of its directions|a network whose weights line up with an invariant manifold]] the source shows the alignment and calls the set attractive. The experiment here shows a case in which the same picture comes from growth along a set that repels. To tell the two apart one has to measure the distance and not the share. The experiment does not say which of the two happens in the network of the source, which has other data, more tokens and rare tokens.
- **What was measured before.** For convolutional networks on rotated images [[nordenfors2025optimization]] track the distance to the set of equivariant weights during training. [[nordenfors2025data]] (Section IV) do so with a penalty on the part across the set: with the weakest penalty the weights drift off the set, with a strong one they stay close. [[zhao2026architecture]] (Section 6.2) show two hidden units that start nearly equal and slowly move apart. New here are the transformer, the starts near zero, the comparison of the share with the distance, and the curvature across the set along the path.
- **Noise can also attract.** For symmetries that the loss of every single example has, such as an exchange of units, the noise of minibatches can pull the weights towards the symmetric set ([[chen2023stochastic]]). A renaming of the tokens changes the loss of a single sequence. So here the noise does not vanish on the set, and it pushes the weights off it.
- **The size of the start matters.** With $s=0.1$ some of the starts end far from the set: the share after training is 0.34 on average, and larger than one half in one of the six. Such a network has learned the task with weights that treat the tokens differently.
- **Limits.** One architecture without feed-forward layers, five tokens and one task. The queries and keys are one merged matrix. With separate matrices zero would still not be a critical point, because the output map reads the last token directly. But the flow from zero would keep the query and key matrices at zero, and the time until attention forms would grow as $s\to0$.
