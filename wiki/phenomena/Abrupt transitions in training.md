---
type: phenomenon
summary: "Long plateaus followed by sudden drops in loss, as a capability switches on."
home:
  - "[[Phenomena]]"
  - "[[Scale and emergence]]"
  - "[[Training dynamics]]"
prerequisites: ["[[Grokking]]"]
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> A model trained on a task can stay at a sub-optimal loss for a long time, and then drop to the optimal loss sharply, with the capability it was missing appearing at the drop.

**Abrupt transitions in training** is the pattern of a long plateau in the loss followed by a sudden drop to the optimum. It is distinct from [[Grokking]]: the source of the first report notes that grokking is a fixed-dataset phenomenon of memorisation of the training data, while the abrupt learning it studies is a phase of slow learning on fresh data in which the training loss itself is stuck and then falls. It matters because the plateau looks like a phase in which nothing is learned, while during it the model already predicts the easier part of the task and its attention map moves gradually towards the optimal pattern before the loss drops; and because the timing of the drop is not predicted by any account in the wiki. The pattern was reported on transformers trained on algorithmic tasks ([[gopalani2025plateau]]) and, as a division of training into stages, on transformers trained on language and on in-context regression ([[hoogland2024loss]]).

## The phenomenon

The observation is that the loss curve is not smooth. On algorithmic tasks a transformer trained with fresh data at every step keeps its training and test loss at a sub-optimal value for a long stretch, and then both fall together to the optimum, with accuracy rising at the same time.

![[Transformers on algorithmic tasks show abrupt learning after a loss plateau]]

The plateau is not a phase of no learning. During it the model already predicts the easier part of the task — the first output token of the moving-window sum, which copies the first input token — and its outputs carry a strong repetition bias while the hidden states at different output positions become nearly parallel. A measure of the attention map's progress towards its optimal pattern increases gradually during the plateau, before the loss drops.

A second setting puts a plateau on another quantity. A transformer trained on next-token prediction from a subset of the Pile develops five stages whose boundaries are plateaus in the estimated [[Local learning coefficient]], and each boundary coincides with an interpretable change in behaviour or structure: bigram statistics, frequent $n$-grams and positional information, and then the previous-token and induction heads of the induction circuit.

![[Degeneracy plateaus divide transformer training into stages]]

The two settings differ in what is stuck. In the first the training loss is stuck and then falls; in the second the loss falls steadily while the degeneracy of the solution pauses, and the interpretable changes happen at the pauses.

## The smallest model that shows it

The smallest model in which the abrupt drop is computed exactly is a solvable perceptron model of [[Grokking]]. A linearly separable two-class dataset in $\mathbb{R}^D$ is drawn from symmetric densities, a perceptron is trained by gradient flow on a squared loss with $\ell_1$ and $\ell_2$ penalties, and the test error is the fraction of opposite-class samples the sign of the prediction misclassifies.

![[Grokking in a solvable perceptron model is a phase transition]]

The test error falls to zero at a finite time, and near that time it scales as a power of the time to the transition with a critical exponent that depends only on the data distribution at the boundary of the support: $1$ for one-dimensional exponential data, $(D+1)/2$ for uniform data on shifted balls in $D$ dimensions. The transition is second order in these models. A second solvable model reaches the same conclusion from the other side.

![[First-order phase transition at the grokking transition]]

A fully connected one-hidden-layer network trained to equilibrium by Langevin dynamics on a teacher that mixes a linear and a cubic Hermite component shows a first-order phase transition: the posterior over the input-layer weights becomes exactly a mixture of Gaussians in a joint scaling limit, and in the modular-algebra model the coefficient that measures the test error stays constant until the effective interaction crosses a critical value, and then falls. Both models are solvable idealisations — a perceptron on synthetic data, and one hidden layer in a scaling limit — and neither is a trained network on a task; the transition in each is a property of the model, computed exactly, not a measurement.

## Explanations

Nothing in the wiki derives the drop from the task, the architecture and the hyperparameters. The accounts below say what is happening during the plateau, and none predicts when it ends.

### The slow part is the attention map

On algorithmic tasks the gradual quantity is the attention map. The optimal attention pattern of the moving-window sum — each output token attending to the two input tokens it needs — is learned slowly during the plateau, and interventions confirm the direction of causation: multiplying the attention scores of the optimal position pairs by a constant $c > 1$ shortens the plateau and removes the repetitions and the representation collapse, and $c < 1$ does the opposite.

![[Transformers on algorithmic tasks show abrupt learning after a loss plateau]]

The paper reports no mechanism that predicts the drop time from the attention dynamics.

### A capability appears where the degeneracy of the solution pauses

In the language and in-context regression settings, the account is in terms of the [[Loss landscape]]: the training trajectory pauses at plateaus of the estimated degeneracy, and the interpretable changes — the induction heads, the acquisition of in-context learning — happen at those pauses. The paper leaves the connection between the singular learning process and stagewise development as an open question, and states that establishing a causal link between increasing degeneracy and structure development is beyond its scope.

### A phase transition of the trained model

In the two solvable models the abruptness is a property of the equilibrium of the trained model, not of the training trajectory: the test error of the perceptron model falls to zero with a critical exponent, and in the modular-algebra model of the teacher–student model the coefficient that measures the test error stays constant until a saddle crosses in action value. These accounts explain the shape of the transition in their models, and neither says when a real network's transition happens.

## How robust is it?

The pattern has been reported in several settings, but each report is about one training run of one model on one dataset.

- **Tasks and models.** The abrupt drop is reported on the moving-window-sum task and a suite of other algorithmic tasks with one-layer transformers with linear attention, and with softmax attention, more layers and heads, other optimizers and hyperparameters (Appendices F and G of the source). The representation collapse and the repetition bias also appear in the early pre-training of Pythia models from $14$M to $2.8$B parameters and of OLMo-2 $7$B.
- **Where the drop is not sudden.** The plateau is a phase of slow learning on fresh data, not of memorisation: there is no generalization gap in this setting, and the source of the drop is the attention map, not a delayed improvement in test performance. It is distinct from the grokking transition, which the same source notes is a fixed-dataset phenomenon.
- **What changes it.** Biasing the attention map towards its optimal pattern shortens the plateau; biasing away from it lengthens it. In the solvable perceptron model, the $\ell_1$ penalty keeps the grokking probability finite for an infinitesimal class gap where the $\ell_2$ penalty does not, and gives a shorter grokking time at equal strength.
- **What is not known.** No account in the wiki predicts the drop time from the setup, and the stage division of the language model is one training run per model, validated by independent seeds and by a one-layer model with the bigram stage ending at the same checkpoint.

## What is not understood

- **When the drop happens.** None of the sources predicts the time of the drop from the task, the architecture and the hyperparameters. The solvable models compute the exponent of the transition but not its time in a trainable network, and the attention account measures the gradual progress without deriving the sudden end.
- **Why the transition is abrupt.** The first-order account explains abruptness as a crossing of saddles in a scaling limit; the perceptron account explains it as a critical exponent of a solvable flow. Whether the abruptness of a trained transformer on a task has a common origin is open, and the planned page [[Origin of abrupt capability transitions]] collects the question.
- **The relation to [[Emergent capabilities]].** The drop in loss on algorithmic tasks and the appearance of a capability with scale are reported in different settings, and no source in the wiki connects them.
