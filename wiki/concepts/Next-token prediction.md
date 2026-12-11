---
type: concept
summary: "The objective that trains a model on the conditional distribution of the next token, and what it does and does not force the model to learn."
home:
  - "[[Architectures]]"
  - "[[Scale and emergence]]"
prerequisites: ["[[Cross-entropy loss]]", "[[Transformers]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Next-token prediction trains a model on the conditional distribution of the next token after every prefix, which fixes what the model can represent but does not force it to compute an answer rather than a shortcut that fits the training data.

**[[Next-token prediction (definition)|Next-token prediction]]** is the objective that trains a language model one token at a time: after each prefix, the model gives a probability to every token of the vocabulary, and training raises the probability it gives to the token that actually comes next. It is the objective with which the language models of [[Transformers|transformer]] pretraining are trained ([[bachmann2024pitfalls]], [[olsson2022induction]]), and its consequences are the subject of this page. The first consequence is a fact about what the objective can represent: by the chain rule of probability, any distribution over sequences is the product of its conditionals, so a model that gives the right conditional after every prefix has the whole distribution, and nothing about the objective restricts the class of distributions it can express. The second is about what training on text asks of the model: at each prefix it asks for the distribution of the token that follows, and the answer at an early position may depend on tokens that come much later.

What the objective asks for, then, is a conditional distribution at every prefix, and not a statement about how the model computes it. The two are easy to conflate, because a model that reproduces the distribution of the data reproduces its plans too. The distinction that matters is between the two phases of next-token prediction, which [[bachmann2024pitfalls]] separate: **teacher-forced training**, in which the model reads the ground-truth tokens before the one it predicts, and **autoregressive inference**, in which it reads its own. The page states what the objective is, what it can represent, and where training on it has been shown to fail; the failure is a property of the objective and not of one architecture.

## Intuition

The objective is one conditional per prefix. Write a sequence as a prefix $u$ and a response $r = (r_1, \dots, r_T)$, and let the model give $\mathbb{P}(r_t \mid u, r_{<t}; \theta)$ to the $t$-th response token. The chain rule of probability factors the distribution of the response as

$$\mathbb{P}(r \mid u) = \prod_{t \in [T]} \mathbb{P}(r_t \mid u, r_{<t}),$$

and the loss at each step is the [[Cross-entropy loss]] over the vocabulary, so the objective is the expected sum of the logarithms of the model's factors. So what training asks for is a whole distribution at each step, not a single answer: the model is scored by the probability it puts on the token that occurs, so what it is asked for is a distribution over all the tokens of the vocabulary.

This is why the objective can express any distribution at all. [[Every sequence distribution is represented by a next-token predictor|Fact 1]] of [[bachmann2024pitfalls]] makes it precise: set the model's conditional equal to the data's conditional at every prefix, and sampling from the model one token at a time reproduces the data exactly. No structure of the sequence, and no length of the response, is lost in the factorization. The defence of next-token prediction as a way to model thinking rests on this fact: if the model is expressive enough, the argument goes, the objective loses nothing.

What the fact does not say is that training finds that model. The conditional that the objective asks for at step $t$ is the distribution of $r_t$ given the prefix **and** the true tokens $r_{<t}$. Under teacher forcing the model reads those true tokens, so the question it is trained on is easier than the question it faces at inference, where it reads its own output. A model can fit the training question by reading the answer's prefix instead of computing the answer, and then the part of the answer that has to be computed in advance is left without supervision. This is the gap between what the objective can represent and what training on it selects, and it is where the failure of this page lives.

> [!intuition] One conditional per prefix, and two phases
> The same weights are used in two different questions. During training, the model is asked for the token after a prefix that contains the true answer so far. During inference, it is asked for the token after a prefix that contains its own answer so far. The objective is defined on the first question; the model is used on the second.

## The smallest model that shows it

The smallest model that shows what the objective forces is a sequence of two tokens. The chain rule is then $\mathbb{P}(r_1, r_2 \mid u) = \mathbb{P}(r_1 \mid u) \, \mathbb{P}(r_2 \mid u, r_1)$, and a table of conditional probabilities, one row for each prefix, is a next-token predictor that represents the distribution exactly. Nothing in the representation requires the model to look ahead, to plan, or to compute anything about $r_2$ when it assigns the probability of $r_1$; it requires only that the table agree with the data at every prefix.

The smallest task that shows the failure is the one [[bachmann2024pitfalls]] design: [[Path-star graph path-finding|path-finding on a path-star graph]]. The graph has a central start node with $D$ paths leaving it, exactly one of which ends at the goal. The model reads the adjacency list, the start and the goal, and must emit the path from the start to the goal. The task is easy in one direction and hard in the other. Read from the goal backwards, each step is local: the path that leaves the goal is unique, so the node before the current one is found by a scan of the adjacency list. Read from the start forwards, the first node is the one that lies on the path to the goal, and finding it requires the whole path.

Teacher forcing gives the model the answer's prefix. Once the first node is given, every later token can be fitted by the local step, which is a shortcut that does not solve the task: it follows whichever path the revealed prefix is on, whether or not that path ends at the goal. The shortcut fits the training data and gives the later tokens a low loss, so the gradient that would teach the first node is small; the first node then has to be learned from its own supervision alone, and it is a function of the whole path. The source calls the shortcut the Clever Hans cheat and the starved token the indecipherable token.

## Formal statement

The objective is a condition on the setup, not a result, and the page records it as one.

![[Teacher-forced next-token objective]]

The first formal statement is the representation fact: the objective loses no distribution.

![[Every sequence distribution is represented by a next-token predictor]]

The second is about the task on which training fails. It needs the task to have the structure the argument uses, which is a condition on the target.

![[Lookahead task with sensitive leading tokens]]

Under that condition, learning from the leading tokens alone takes time exponential in the number of subroutines.

![[Teacher-forced training needs exponential time on a lookahead task]]

The task of the experiment is an instance of the condition, and the page records it in full.

![[Path-star graph path-finding]]

What is observed on it is the next statement.

![[Teacher-forced transformers fail in distribution on path-star path-finding]]

The statements together say something narrower than "next-token prediction cannot plan". The first is about representation and holds for every distribution. The second is about learning time, under a condition on the task. The third is an observation on one synthetic task, in transformers of two sizes. None of them says that a language model trained on text cannot plan; they say that the objective does not force a model to compute an answer in advance, and that on the path-star task, where it must, training on the objective does not.

## Evidence and limits

The evidence for the failure is the path-star experiment, and the paper's two interventions locate its cause. Reversing the response, so that the model predicts the path from the goal to the start, makes the task local in the direction of prediction, and the same models then reach near-perfect accuracy on the graphs of degree at most 10. Teacherless training, which replaces the revealed answer prefix with dummy tokens, removes the shortcut, and a pretrained GPT-2 large then solves most of the graphs, while models trained from scratch mostly fail to fit even the training data. The source says that the reversal confirms that the right-to-left solution is not only expressible by the architecture but also learnable by gradient descent, and that the teacher-forced model in the forward direction does not find it.

The same objective is also the one under which in-context learning appears. In transformer models trained on natural text with it, induction heads form during a narrow window early in training, and in-context learning develops at the same time: before the window the model's loss largely stops improving around token 50 of a context, and after it the loss continues to fall beyond that point.

![[Induction heads form during the phase change of in-context learning]]

The mechanism the paper points to is a circuit that completes a repeated pattern, and its ablation of small attention-only models finds that removing the heads that score as induction heads removes almost all of their in-context learning.

![[Removing induction heads removes most in-context learning of small models]]

The limits are the ones the source states.

- **The argument is not a theorem.** The paper says in its Appendix A that its arguments are conceptual and empirical and that it has no formal proof, and Proposition 3 is an informal complexity argument under the conditions of its Remark 1. The representation fact is the only statement on the page that is a proof.
- **One synthetic task.** The failure is demonstrated on path-star graphs; an appendix studies three-digit addition, where the paper says the results hint at a Clever Hans cheat rather than demonstrating a failure. The paper says it has not shown the failure for very large models, and that it has not characterized the range of tasks on which it occurs.
- **Corner cases.** Remark 1 of the source lists the ways in which the first token becomes learnable anyway: a prior from pretraining that favours the right subroutines, a graph small in proportion to the training data, which lets the model memorize, and a short path. Each of these shortens or removes the search over compositions that the exponential-time argument is about.
- **What the reversal does not show.** The reversal shows that the solution is learnable when the answer is revealed in the direction in which the model predicts. It does not show that the forward task is unlearnable without teacher forcing; the paper's comparison is with teacherless training on the same graphs.
- **The in-context evidence is causal for small attention-only models and correlational for larger ones.** For small attention-only models the paper presents what it calls strong, causal evidence: removing the heads that score as induction heads at test time removes almost all of their in-context learning. For larger models with MLPs it presents correlational evidence, and it has no ablations for its full-scale models.

> [!open]
> Whether the failure occurs on natural text, and on tasks whose answers have the same lookahead structure as a path, is left open by [[bachmann2024pitfalls]]. The page [[Origin of abrupt capability transitions]] is about when and why a capability appears suddenly rather than gradually, and [[In-context learning as Bayesian inference]] is a case in which what the objective asks for is a posterior over the task in the prompt.

## Relation to other ideas

**In-context learning.** The conditional that the objective asks for is a function of the whole prefix, and [[In-context learning]] is the behaviour that results: the model infers the task from the examples in the prompt and predicts as that task would, without any change to its weights. [[Induction heads]] is the page on the circuit behind it, and [[In-context learning as Bayesian inference]] reads the conditional as a posterior over the task that generated the prompt. The two lines of work on this page train the same objective, one on text and one on path-star graphs.

**Chain of thought.** If an intermediate token is easy to compute and the answer's leading token is not, then letting the model emit the intermediate token first changes the prefix it reads before it predicts the answer. [[Chain-of-thought expressivity]] is the page on how emitting such tokens enlarges what a fixed-depth transformer can compute, and the source of this page says that training with chain-of-thought supervision is an immediate way to circumvent the failure, echoing work on learning with intermediate steps.

**Length generalization.** The failure on path-star graphs is in distribution, on graphs of the same topology as the training graphs, so it is not a failure to extrapolate to longer inputs. [[Length generalization]] is the separate question of what happens when the test sequences are longer than the training ones.

**Calibration and hallucination.** A model trained on the objective is trained towards the conditional distribution of the data. [[Hallucination and calibration]] is the page on the argument that a calibrated model must sometimes state falsehoods, and it starts from the same object: the conditional distribution that the objective fixes.

**Beyond next-token prediction.** The source's alternative is teacherless training, which predicts several future tokens from a prefix that does not reveal the answer. It is not the only alternative, and the paper reports it as preliminary: most of its from-scratch models cannot fit the training data under it. The page takes no position on which objective is better, because the paper's comparison of teacherless and teacher-forced training is confined to path-star graphs and to a three-digit-addition study whose results it says only hint at the cheat.
