---
type: path
summary: "The attention mechanism, the expressivity of transformers, induction heads, in-context learning and linear attention models."
prerequisites: []
review: draft
---

For a reader who trains transformer language models and wants to know what is known about what the attention layer computes with weights chosen by someone, and what training has been shown to find. At the end they will know the constructions of what a transformer can express, from universality through circuit classes to chain of thought; the solvable linear attention model in which in-context learning is an exact computation; and the mechanism-level evidence from induction heads, together with the open question of whether any of these accounts describes what a large pretrained language model computes.

## Steps

1. [[Transformers]]: the architecture this path is about — a stack of layers in which all mixing between tokens happens in one attention layer and each token is transformed on its own, so a signal travels between any two positions in a constant number of steps.
2. [[Attention mechanism]]: the layer itself, read three ways — a kernel smoother over the tokens, an associative memory written as outer products and read by a matrix-vector product, and the learned router that induction heads show forming in training.
3. [[Expressivity of transformers]]: what the architecture can represent with the best choice of weights — universality for sequence-to-sequence maps on the positive side, and the limits set by depth, precision and circuit complexity on the other.
4. [[RASP]]: a programming language whose programs correspond to transformer computations, used to reason about what attention can express and to predict how many layers and heads a task costs.
5. [[Circuit complexity of transformers]]: the classes of Boolean circuits that bound a single forward pass — what unique hard attention, averaging attention and logarithmic precision each place a transformer inside.
6. [[Chain-of-thought expressivity]]: how emitting intermediate tokens before answering enlarges the class of problems a fixed-depth transformer can solve, from almost nothing at logarithmic steps to exactly polynomial time at polynomial steps.
7. [[Linear attention model]]: the solvable model system — a transformer layer with the softmax removed — in which one layer given weights performs one step of gradient descent on the examples in its input, and layers stack into further steps.
8. [[In-context learning]]: the phenomenon the model explains — a trained sequence model learns a task from examples in its input with no weight update, and in controlled settings predicts like the estimator of the function class its prompts come from.
9. [[In-context learning as gradient descent]]: the account that reads the forward pass as running a learning algorithm on the prompt, its constructions for linear and softmax attention, and the trained models whose predictions match them.
10. [[Training dynamics of attention]]: the learning side — how the attention weights move from uniform during training to concentrated on the context tokens that discriminate the next token, and what happens when the concentration collapses.
11. [[Induction heads]]: the learned routing made empirical — attention heads that complete a repeated pattern, which form in a narrow early window at the same time as the jump in in-context learning, and whose removal takes most of that ability away in small attention-only models.
12. [[In-context learning in pretrained language models]]: the open question the path ends at — whether the mechanisms found in small models trained on synthetic tasks operate in large language models pretrained on natural text, or whether in-context learning there runs on other computations.
