---
type: architecture
summary: "Theory specific to networks that reuse their weights across time."
aliases: [RNN, Recurrent neural networks]
home: "[[Architectures]]"
prerequisites: []
review: draft
---

> [!claim]
> A recurrent network applies one transition to a hidden state at every step of a sequence, so its state is a fixed-size summary of the past; its gradient is a product of Jacobians, which the theory bounds when the recurrent weights contract or are orthogonal, and recurrent models matched to a transformer have not learned in context on the data where the transformer does.

A **recurrent network** is the architecture that reads a sequence one step at a time and carries what it has seen in a hidden state. The same weights are applied at every step, so the number of parameters does not grow with the length of the sequence, and the state at a step is a function of the state before it and the input at that step. This page states what the architecture is, what its weight sharing assumes, and the theory that is specific to it: the analysis of its gradient as a product of Jacobians, the orthogonal recurrence that bounds that product, and an empirical comparison with a transformer on data that makes the transformer learn in context. What a recurrent network can compute with unbounded precision and when a random one becomes chaotic are the subjects of two planned pages, linked under open questions.

## Definition

![[Recurrent network (definition)]]

The definition is the *vanilla* recurrent network. Unrolling the recurrence gives a chain of $T$ steps that share the matrices $A$, $U$ and $b$; this is why the gradient analysis below is an analysis of a product over steps. A gated variant replaces the update with one that has learned gates and is a different architecture; the results on this page are stated for the recurrence above unless they say otherwise.

## What its structure assumes

The architecture makes four commitments that the results below inherit.

- **A fixed-size state.** The state has $m$ entries at every step. Everything the network carries from the past to the future passes through those $m$ numbers, and given $h_{\tau-1}$ the earlier inputs no longer enter the next step. The state is a sufficient statistic of the past by construction, not by training.
- **One transition at every step.** The matrices $A$, $U$ and $b$ are shared across time. The number of parameters of the recurrence, $m^2 + md + m$, is therefore independent of the sequence length, and the map applied at every step is the same.
- **Sequential computation.** Step $\tau$ needs the state at step $\tau - 1$, so the steps cannot be evaluated in parallel. A self-attention layer, by contrast, acts on all positions of its input at once ([[Transformers]]).
- **Any sequence length.** The definition does not fix $T$. The same network applies to a sequence of any length, and the results below hold at every length: they name the regime as independent of the statement.

The initial state is part of the setup: the source leaves it to the user, set to zero or learned. This page takes it at zero; a learned or input-dependent initial state adds parameters and changes the first step, and nothing in the later steps.

## Theory specific to it

**The gradient is a product of Jacobians.** Unroll the recurrence and the network is a chain of $T$ steps that share $A$. The derivative of a later state with respect to an earlier one is therefore a product of one Jacobian per step, and the derivative of the loss is a sum of such products ([[pascanu2013difficulty]], Section 2.1). Whether the product shrinks or grows is decided by the size of its factors: if every factor has norm below one the product decays exponentially in the number of steps, and if the largest absolute eigenvalue of the recurrent matrix exceeds the reciprocal of the derivative bound, the product can grow; in the linear case the threshold is one. The source turns this into a condition on the recurrent matrix.

![[A recurrent network's gradient decays exponentially when its recurrent weights contract]]

The condition the proof uses is on the operator norm of $A$ relative to the bound $\gamma$ on the derivative of the activation; the paper states it with the largest absolute eigenvalue. For the hyperbolic tangent $\gamma = 1$, so a recurrent matrix of operator norm below one suffices; for the logistic sigmoid $\gamma = 1/4$, so the bound is four ([[pascanu2013difficulty]], Section 2.1). The statement is about the long-term components of the gradient, not about the whole gradient: a vanishing component means that a change in an early step has little effect on a late loss, and the source says that when the long-term components vanish the model cannot learn correlations between temporally distant events. The source also states the other direction, that long-term components can grow only if the largest eigenvalue of the recurrent matrix exceeds the reciprocal of the same bound; the linear case is proved in its appendix under a diagonalizability assumption.

**An orthogonal recurrence keeps the norm.** The same product gives a sufficient condition for the transported part of the gradient not to explode. If the recurrent matrix is orthogonal, each factor of the product has norm at most the largest absolute derivative of the activation, and the norm of the part of the gradient transported through the recurrence is bounded by that number to the power of the lag times the gradient's norm at step $T$.

![[An orthogonal recurrent weight matrix keeps the back-propagated gradient from growing]]

An orthogonal matrix preserves the norm of the state, so the recurrent step neither stretches nor shrinks it; what remains in the bound is the activation. With the ReLU activation, unless all the activations are killed at one layer, the largest derivative is one, and the bound is constant in the number of steps. The source constructs a parameterization that keeps the matrix unitary throughout training and reports experiments on long-dependency tasks, where it solves a copying-memory problem at lags of up to 500 steps and is comparable to an LSTM on the adding problem ([[arjovsky2016unitary]], Section 5). The bound is a statement about the part of the gradient with respect to a hidden state that is transported through the recurrence; it is a sufficient condition, not a claim that training finds an orthogonal matrix or that an orthogonal matrix makes the trained network better on every task.

**What training finds on data that makes a transformer learn in context.** A bound on the gradient says what can be transported through the recurrence; it does not say what a trained network computes. The empirical result below compares recurrent models with a transformer on the same data.

![[Recurrent models do not learn in context on data that makes a transformer do so]]

The comparison holds the data, the encoders and the loss fixed and varies the architecture: a vanilla RNN or an LSTM is matched to the transformer in depth, number of parameters and hidden size, with a hyperparameter search for every architecture, and trained on bursty [[Omniglot]] image-label sequences with 1600 classes ([[chan2022data]], Section 3.3). On the four-shot two-way in-context evaluation the recurrent models never rise above chance, while the transformer does; the transformer also does better at in-weights learning, so the difference is not that the recurrent models are more biased towards in-weights learning. The result is one dataset, one sequence format and one training budget. It does not say that recurrent models cannot learn in context on other data, and it is about the gated and vanilla models the source trained, not about every network of the architecture.

What the theory does not say is as important as what it says. The gradient conditions bound the size of a product; they do not say which function a trained network computes, and they do not say that a small gradient is uninformative. The result above says that vanishing long-term components make correlations between distant steps impossible to learn; it does not say that a recurrent network cannot learn a long dependency when those components do not vanish. The in-context comparison is empirical and covers one dataset, and none of the results says that an orthogonal or contracting recurrence is what training finds.

## Open questions

- **What does a trained recurrent network compute?** The gradient analysis bounds transport, and the in-context result is a comparison on one dataset. Which algorithm a trained recurrent network implements, and whether it is the same across data and sizes, is open; the general question is [[Feature learning in deep non-linear networks]].
- **How long a dependency can it learn?** The product-of-Jacobians analysis gives a timescale for the gradient, not for the function. A mean-field theory of signal propagation in random recurrent networks would state the timescale at which correlations between two input sequences decay; the planned page [[Chaos in recurrent networks]] collects that theory, and this page does not state it.
- **What can it compute with unbounded precision?** The planned page [[Computational power of recurrent networks]] will collect what is known about what a recurrent network can compute when its precision is not limited.
- **What does gating change?** The gradient bound is stated for the vanilla recurrence, and a gated cell replaces the update with one that has learned gates. The empirical comparison above includes an LSTM but does not isolate which part of the gating helps. Whether gating improves trainability, expressivity, or both, is open.
- **Does the in-context failure hold beyond one dataset?** The source tests one data distribution, two recurrent architectures and one training budget. Whether the failure persists for other data, other sizes and longer training is open.
