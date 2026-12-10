---
type: concept
summary: When a sequence model trained on short inputs keeps working on longer ones, and the settings in which it does not.
home:
  - "[[Architectures]]"
  - "[[Scale and emergence]]"
prerequisites: ["[[Transformers]]"]
architectures: ["[[Transformers]]"]
status: partial
review: draft
---

> [!claim]
> A transformer trained on short sequences sometimes keeps working on longer ones and sometimes does not: with the architecture held fixed, changing the position encoding or the task changes the outcome. In the language-model experiments of this wiki, a model with a fixed linear penalty on distance keeps improving its perplexity to about three times its training length, while a sinusoidal model of the same kind degrades a few dozen tokens past it; on ten reasoning tasks, a model with no position encoding at all does best.

**Length generalization** is the property of a sequence model that, trained on inputs of at most some length, still performs on longer inputs, as [[Length generalization (definition)]] states it. It matters because context is expensive: the cost of attention grows with the square of the sequence length, so a model trained on short sequences and used on long ones is cheaper to train by that factor, and [[kazemnejad2023impact]] gives as the reason it matters that a larger context lets a model use more in-context examples, take more reasoning steps and generate longer text (Section 1). It is also a sharp test of what a model has learned: a model that has learned the algorithm of a task, rather than a rule that happens to work at the lengths in its training data, keeps working when the inputs grow, which is how [[zhou2023what]] frames it.

The wiki's evidence comes from four papers and divides by setting. In language modelling, a transformer with sinusoidal position embeddings degrades a few dozen tokens past its training length, and a transformer with a fixed linear penalty on distance instead of position embeddings keeps improving to about three times it. On synthetic reasoning tasks, a decoder-only transformer with no position encoding at all performs on par with or better than four explicit encodings, and on the same kind of tasks sampling the positions of each batch from a much larger range raises accuracy over the same encodings without randomization. On algorithmic tasks, whether a task generalizes at all is predicted, in the paper's account, by whether it has a short program in a language that compiles to transformer weights.

## Intuition

A transformer without position embeddings defines a function of any input length: attention, the feed-forward network and the token embedding all act on a number of vectors that the weights do not fix. So length generalization is possible in principle for such a transformer, and the question is whether the function that training finds is the right one at a length it never saw.

Three things can go wrong, and the results of this page separate them.

- **The position information leaves its range.** A learned position embedding has no vector for a position beyond the longest training sequence, and [[ruoss2023randomized]] describes every encoding trained on positions up to a maximum as out of distribution beyond it, relative encodings included. [[press2022train]] attributes the failure of the sinusoidal model to its position representation, and [[ruoss2023randomized]] shows that sampling positions from a wider range during training removes the failure.
- **The learned algorithm uses the length.** A task can be solved at the training lengths by a rule that does not extend, such as one that reads an index in a way that only works below a threshold. [[zhou2023what]] argues that the tasks that generalize are those with a short program in RASP-L, a language whose programs compile to transformer weights at every length.
- **The task has no length-uniform solution of that kind.** Some tasks, such as addition and parity as usually presented, are not solved by a short program of that kind, and the models trained on them fail at longer lengths in the paper's experiments.

## The smallest model that shows it

The smallest setting in which both outcomes appear is a decoder-only transformer trained from scratch on one algorithmic task, in [[zhou2023what]]. On a counting task — the prompt gives two numbers and the model counts from the first to the second — a transformer with learned position embeddings, trained on sequences of up to 50 tokens, reaches near-perfect exact match on sequences of 100. The paper's explanation is that the task has a short program: find the most recent start marker, read the two numbers, and then increment the last output token until the second number is reached. That program works at every length, so a model that learns it generalizes. On copying a string whose tokens repeat, the same architecture and training procedure fail at ten tokens beyond the training length, and the paper says no short program of the same kind solves that task.

The contrast is the content of the page: the architecture is held fixed and the task changes, and the outcome changes with it.

## Formal statement

The property itself is a definition, not a result.

![[Length generalization (definition)]]

The first group of results is about language modelling with a transformer. With sinusoidal position embeddings the model does not extrapolate.

![[Sinusoidal positional encodings do not extrapolate to longer sequences]]

With a fixed linear penalty on the distance between query and key in place of the position embeddings, the same kind of model does.

![[A linear distance bias lets a language model extrapolate to longer sequences]]

The second group is about synthetic reasoning tasks, where the training length is a parameter of the experiment. The first result compares four explicit position encodings and no encoding.

![[Decoder-only transformers without positional encoding extrapolate better than with explicit encodings]]

The second changes the positions seen during training rather than the encoding.

![[Randomizing positional encodings during training improves length generalization]]

The third group is about algorithmic tasks and asks which of them generalize. Tasks with a short program in RASP-L do.

![[Algorithmic tasks with a short RASP-L program length-generalize]]

Tasks without one do not.

![[Algorithmic tasks without a short RASP-L program do not length-generalize]]

A scratchpad changes the input and output format, and it can move a task across that line. On parity it makes the task generalize.

![[A scratchpad makes parity length-generalize]]

On the mode task, which generalizes without help, it does the opposite.

![[A scratchpad hurts length generalization on the mode task]]

The paper's account of the difference is stated as a conjecture.

![[RASP generalization conjecture]]

## Evidence and limits

The evidence is of three kinds, and none of it is a theorem about a trained network.

- **Language modelling.** [[press2022train]] measure perplexity on WikiText-103, Toronto BookCorpus and a 461 GB corpus, and the result repeats at model sizes up to 1.3 billion parameters: the model trained on 1024 tokens reaches a perplexity of 8.9 at 2024 tokens, against 9.16 at 1024, and matches a sinusoidal model trained on 2048 tokens. But perplexity is not downstream accuracy: [[kazemnejad2023impact]] report that ALiBi, the method of that paper, is not the best encoding on their reasoning tasks, and that its apparent length generalization on text can be reproduced by a window attention mask, citing Chi et al. (2023). The two are about different measures and different settings: the first is perplexity on natural text, the second exact-match accuracy on synthetic tasks.
- **Synthetic reasoning tasks.** The comparisons of [[kazemnejad2023impact]] and [[ruoss2023randomized]] are on tasks with a fixed generative rule, models of about 107 million and 250 thousand parameters trained from scratch, and exact-match accuracy. The training length is a parameter of the experiment and the test lengths are a range above it: up to twice the training length in one paper and from 41 to 500 tokens in the other, and the results say nothing about natural text.
- **Algorithmic tasks.** The results of [[zhou2023what]] are on seven tasks, with and without a scratchpad, and a decoder-only transformer with learned position embeddings, and the account in terms of RASP-L is a conjecture, not a proof. The paper says it is phenomenological: it predicts which tasks generalize, and does not claim that the trained weights are close to the compiled program.

What no result on this page shows is a guarantee for any architecture, or accuracy on a downstream task at a length far beyond the training length: the language-model results are perplexity, and they improve to about two to three times the training length and then maintain rather than improve; the reasoning results test up to twice the training length in one paper and up to twelve times in another; and every one of them is an observation about models that were trained and evaluated in one laboratory setting. The largest model here has 1.3 billion parameters and is trained from scratch on text, and the reasoning models are trained from scratch on a single task; [[kazemnejad2023impact]] say they could not study how large-scale pretraining affects the encodings (Limitations). In the experiments of [[zhou2023what]], four of seven tasks generalize and three do not.

The two papers report different orderings of the encodings, in different settings. [[press2022train]] reports that ALiBi extrapolates better than the alternatives on natural text, while [[kazemnejad2023impact]] reports that on their reasoning tasks ALiBi is in the middle of the explicit encodings and no position encoding is best. The first is about perplexity on text, the second about exact-match accuracy on synthetic tasks.

## Relation to other ideas

- **Positional encoding.** The results here are about how far a trained model extrapolates; the planned page on [[positional encoding]] is about how order information enters the architecture and what that does to what it can express.
- **In-context learning.** A larger context lets a model use more [[in-context learning|in-context]] examples, which [[kazemnejad2023impact]] gives as one reason length generalization matters; a model that only works at its training length cannot use a longer prompt.
- **Chain-of-thought expressivity.** [[A scratchpad makes parity length-generalize]] and [[A scratchpad hurts length generalization on the mode task]] are the two directions of the same intervention, and the planned page on [[chain-of-thought expressivity]] is where the general question belongs.
- **Grokking and simplicity bias.** [[zhou2023what]] states the conjecture in terms of the shortest RASP-L program that fits the training set, and the [[simplicity bias]] is the wiki's page on the general claim that networks learn simple rules first; [[grokking]] is the delay of generalization on a fixed task.
- **Next-token prediction.** The decoder-only models here are trained by [[next-token prediction]], on a corpus in the language-model results and on task instances in the reasoning results; the encoder-only model of [[ruoss2023randomized]] is not.
