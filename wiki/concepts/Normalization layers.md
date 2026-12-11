---
type: concept
summary: Layers that standardize a network's activations — batch normalization over the mini-batch and layer normalization over the units of one example — and what is known about their effect on optimization.
home: "[[Optimization]]"
prerequisites: ["[[Loss landscape]]", "[[Gradient descent (definition)]]"]
status: partial
review: draft
---

> [!claim]
> Normalization layers standardize a layer's inputs before the rest of the network sees them: batch normalization over the mini-batch, layer normalization over the units of one example. For batch normalization, a per-layer bound relates the loss gradient in a layer's activations to the gradient without the normalization, with two non-negative terms removed and a factor set by the gain and the standard deviation; for layer normalization, the output is proved to be unchanged when the whole weight matrix is rescaled and all incoming weights are shifted. How much of their effect on training this explains is partly proved per layer and partly measured.

**Normalization layers** are layers inserted between a linear layer and its nonlinearity that subtract a mean and divide by a standard deviation, then rescale and shift the result with parameters learned with the rest of the network. [[ioffe2015batch]] introduced batch normalization, which computes the statistics over the mini-batch, and [[ba2016layer]] introduced layer normalization, which computes them over the units of a single example. They matter because they change the optimization problem that training solves, not only the scale of its inputs, and because a batch-normalized network can be trained with saturating activations where the same network without it cannot. They sit between the study of how signals propagate at initialization ([[Initialization schemes]], [[Vanishing and exploding gradients]]) and the study of the loss landscape ([[Loss landscape]], [[Sharpness]]).

## Intuition

A layer's inputs change as the layers below it are trained, and their scale can drift with depth. Normalization removes the part of that change that is a shift and a rescaling: it fixes the mean and the variance of the summed inputs — per unit over the mini-batch for batch normalization, across the units of one example for layer normalization — and then lets the network undo the fixing with a learned gain and shift if that is better. The two layers differ in what they average over. Batch normalization averages each unit over the examples of the mini-batch, so its output for one example depends on the batch it is in at training time; layer normalization averages over the units of one example, so its output does not.

The gain and the shift are what keep the layer from losing representational power: with the right gain and shift the layer computes the identity, and the network can recover the unnormalized activations if they are what it needs. The definition of the layer is where this is made precise.

![[Batch normalization (definition)]]

The reason a normalization layer changes optimization is visible in the gradient that passes through it. For a unit with normalized outputs $\hat a_j$ and gain $\gamma_j$, the gradient of the loss with respect to the pre-normalization outputs is the gradient with respect to $\hat a_j$, scaled by the gain and divided by the standard deviation, with two components removed: the mean of that gradient over the mini-batch, and its component along $\hat a_j$. The first says that a change of all the outputs together does not change the loss, because the normalization subtracts it; the second says the same for a change along the normalized direction, because the normalization fixes the norm. What is left is the gradient of the network without the layer with two non-negative terms removed, multiplied by the factor $\gamma_j/\hat\sigma_j$; when the gain is no larger than the standard deviation this is no longer than the gradient of the network without the layer, and the loss is flatter in the directions that remain.

The second effect is invariance. Batch normalization is unchanged when the weight vector of one unit is rescaled, because the mean and the standard deviation of that unit scale with it. Layer normalization is unchanged when the whole weight matrix is rescaled and all incoming weights are shifted by the same constant, because both changes move all the summed inputs of a layer together and the layer's statistics absorb them. [[ba2016layer]] states the first invariance in Section 5.1 and derives the second, which is stated below; [[ioffe2015batch]] states the invariance of a batch-normalized layer to a scaling of its whole weight matrix in Section 3.3 and argues that it is why the network tolerates a larger learning rate, since that rescaling leaves the layer's Jacobian unchanged.

## The smallest model that shows it

Take one linear layer with output $a = Wx$, followed by batch normalization, followed by any loss. Take a mini-batch of two examples and one unit, whose pre-normalization outputs are $1$ and $3$. Their mean is $2$ and their standard deviation is $1$, so the normalized outputs are $-1$ and $+1$. If the gradient of the loss with respect to the two normalized outputs is the same for both examples, then the gradient with respect to the pre-normalization outputs is zero: moving both outputs up by the same amount changes neither the mean-subtracted values nor the loss. In the network without the layer, the same move would change the loss.

That is the whole mechanism in one example. The normalization removes the direction in which all examples of a unit move together, and it removes the direction along the normalized outputs, which is the direction in which their spread grows, so the gradient that reaches the layer below is the part of the original gradient that changes the normalized outputs. The bound, with its factor, is the subject of the theorem in the next section, and its proof is the algebra of this paragraph applied to a layer of any width and a mini-batch of any size.

The effect is not specific to batch normalization: [[santurkar2018how]] reports that normalizations which fix the mean and divide by another norm of the activations smooth the landscape similarly (Section 3.3), and reads this as suggesting that the effect of batch normalization may be somewhat serendipitous.

## Formal statement

Layer normalization is defined as a procedure in the same way. It standardizes the units of a layer on one example.

![[Layer normalization (definition)]]

The first theorem makes the intuition above precise for batch normalization. It compares a network that has a batch-normalized layer with the same network with the layer removed, and bounds the squared norm of the gradient of the first by the squared gain over the squared standard deviation times the squared norm of the gradient of the second with two non-negative terms subtracted.

![[Batch normalization reduces the loss gradient in a layer's activations]]

The second statement is the invariance of layer normalization. It says that scaling the whole weight matrix and shifting all incoming weights leaves the output of the layer unchanged, so the loss has flat directions along those changes of the parameters.

![[Layer normalization is invariant to scaling and shifting the weight matrix]]

## Evidence and limits

Batch normalization was introduced to reduce internal covariate shift, the change in a layer's inputs caused by updates to the layers below it. The measurement that the paper makes does not support that account.

![[Batch normalization does not reduce internal covariate shift]]

What the same paper measures instead is the smoothness of the landscape: it measures how the loss and its gradient change along the gradient direction, with and without batch normalization ([[santurkar2018how]], Section 3.2 and Figure 4). The theorem above is the per-layer part of that account, and it is a bound on the activations of one layer, not on the whole parameter space: the loss may contain further nonlinear layers after the normalized one, and the gain and shift are held fixed in the analysis. It does not say that gradient descent converges faster, and it does not identify smoothing as the only mechanism.

The most direct evidence for trainability comes from a comparison in which the activation function is the obstacle: with batch normalization the network trains with sigmoid activations, and without it, it does not. The comparison changes the learning rate, dropout, weight decay, the learning-rate decay, [[Local response normalization|local response normalization]], the shuffling of examples and the photometric distortions at the same time, so it shows that the normalized network trains, not which of the changes is responsible.

![[Batch normalization lets a deep network train with sigmoid activations]]

Layer normalization's own paper reports a case where it does not beat batch normalization: convolutional networks, in preliminary experiments.

![[Batch normalization outperforms layer normalization on convolutional networks]]

Three limits are worth keeping in view. First, the theorem and the invariance are statements about one layer; neither composes into a statement about a deep network. Second, the measurements are on a VGG-like network on CIFAR-10 and a 25-layer deep linear network, and on Inception on ImageNet for the sigmoid comparison; none of the sources here reports a controlled comparison of normalization alone on a transformer or a modern residual network. Third, the invariances are algebraic identities: they say that some directions of parameter space do not change the function, not that training moves faster along the others. Layer normalization's invariance is not a convergence result, and the paper that derives it proves no theorem about optimization.

## Relation to other ideas

Normalization and initialization both control the scale of the activations. [[Initialization schemes]] fixes the scale at the start, and a normalization layer fixes the scale of the summed inputs at every step; the invariances above say that some rescalings of the weights leave the forward pass unchanged.

In a transformer the normalization sits inside or outside the residual branch, and where it sits changes the training. [[xiong2020layer]] compares a transformer with the normalization after the residual addition (Post-LN) and inside the branch, before it (Pre-LN); the Post-LN model needs a learning-rate warmup, which is the measurement of [[Without warmup a Post-LN transformer trains poorly with Adam and with SGD]].

The interaction of weight decay with normalization is the subject of [[Weight decay]]. The invariances above also bear on the margin-maximization account of [[Implicit bias of homogeneous networks]], which is stated for networks whose output scales with their parameters; [[Implicit bias beyond homogeneous models]] asks what replaces that account when normalization breaks the scaling.

What the page does not settle is the mechanism. The per-layer bound and the measurements agree with the smoothing account, but no source here proves that smoothing is what makes a normalized network train faster, and no source here separates the effect of the normalization from the other changes in the sigmoid comparison.
