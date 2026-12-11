---
type: concept
summary: A programming language whose programs correspond to transformer computations, used to reason about what attention can express.
home: "[[Expressivity]]"
prerequisites: ["[[Transformers]]"]
architectures: ["[[Transformers]]"]
status: partial
review: draft
---

> [!claim]
> RASP is a programming language for the transformer encoder whose programs compile to attention heads and layers, and on the eight synthetic tasks of its paper the best of four transformers trained at the compiled size reaches 95.99% to 100% test accuracy.

**RASP** is a programming language for the transformer encoder, proposed by [[weiss2021thinking]] as a computational model for the architecture in the way that finite-state automata model recurrent networks. A program composes operations on sequences: elementwise maps, which correspond to the feed-forward sublayers, and three primitives — `select`, `aggregate` and `selector_width` — which correspond to attention. The paper gives a compilation from a program to a transformer, in which each aggregation becomes an attention head at a layer after its inputs, so a program yields an upper bound on the number of layers and heads that a transformer needs for the task. It writes programs for reverse, histograms, sorting, most-frequent tokens and Dyck languages, and trains transformers at the sizes its programs compile to. RASP matters as a model of what attention can express: the paper says that recognizing a task as representable in a transformer is as simple as finding a RASP program for it, and the structure of the program says what the representation costs in layers and heads.

## Intuition

A transformer reads a whole sequence at once, mixes information between positions only through attention, and applies the same network to each position. RASP takes that as its starting point. A computation has a fixed number of sequential steps, one per layer, and each step either combines values from different positions or transforms the values at each position on its own. The language makes the two kinds of step into two kinds of operation.

- **Elementwise operations are the feed-forward sublayers.** Adding two sequences, comparing a sequence with a constant, or choosing between two sequences by a condition acts at each position separately, as the position-wise network does.
- **Selection and aggregation are attention.** A selector is built by `select` from two sequences, the keys and the queries, and a predicate over pairs of values. It is a matrix with a row for each query position and a column for each key position, and its entry says whether the predicate holds of that pair. `aggregate` takes a selector and a sequence and returns, at each position, the average of the values that the selector marks in that row. The pair is a two-dimensional map-reduce: the selector filters, and the aggregation reduces the filtered values.
- **`selector_width` counts what a selector selected.** Applied to a selector, it returns at each position the number of columns selected in that row. It is how a program counts the occurrences of a token or the number of positions that satisfy a condition.

Two constraints of the architecture become constraints of the language. A program has no input-dependent loop, which reflects that a transformer cannot repeat a sublayer a number of times that depends on its input; the number of sequential steps is fixed by the program's text. And a selector's decision for a pair of positions depends only on those two positions, which reflects that an attention score is computed pairwise. A program is written against sequences of any length: its values are functions, not the sequences that one input produces.

RASP is not a description of a trained transformer. It is a language of solutions that a transformer can be given weights to implement, and the paper's experiments ask whether a transformer of the size a program compiles to can learn the task.

## The smallest model that shows it

A three-line program in the paper computes reverse, which maps a sequence to itself in the opposite order:

```
opp_index = length - indices - 1;
flip = select(indices, opp_index, ==);
reverse = aggregate(flip, tokens);
```

`indices` is the sequence $0, 1, \dots, N-1$, and `length` is a sequence that holds the length at every position. Their difference minus one is therefore $N-1, N-2, \dots, 0$: at position $i$ it holds the index of the position opposite to $i$. `flip` is the selector that at query position $i$ selects the key position whose index equals that value, so each position selects exactly one position, the one opposite it. `aggregate(flip, tokens)` returns at position $i$ the token at the position that `flip` selected, which reverses the sequence.

> [!notation]
> - $N$ — the length of the input sequence.

The program shows how the compilation reads a size off its text. `length` is not a primitive of the compiled model: the paper computes it from an aggregation over `indices`, so it sits in the first layer. `flip` and `reverse` depend on `length`, so the aggregation of `reverse` sits in the second layer. The program therefore compiles to two layers and one head, which is the size that Table 1 of the paper gives for reverse, and the best of four transformers of that size reaches 99.99% test accuracy on the task. Figure 4 of the paper draws the compiled computation flow for this program beside the attention patterns of a trained transformer of the same size.

## Formal statement

The language and the compilation are definitions, and the evidence that the compiled size is enough is empirical.

![[RASP (definition)]]

![[Compilation of a RASP program to a transformer]]

The first experiment trains transformers at the size each program compiles to.

![[A transformer of the size a RASP program compiles to solves the task]]

The second trains smaller transformers, to see whether the compiled size is necessary as well as sufficient.

![[Reducing the layers or heads below the compiled size lowers accuracy]]

## Evidence and limits

The compilation is a mapping at the level of information flow, not a construction of weights. The paper says that a full compilation to concrete transformer weights, including the derivation of MLP weights for the elementwise operations, is beyond its scope (Section 3.1). The experiments therefore test the size that the procedure predicts, not the weights that the program would give a transformer.

The two experiments answer different questions. The first reports the best of four runs for each task and is evidence that the compiled size suffices, at least for a model trained in that setting. The second reports an average test accuracy and is evidence that reducing the size usually lowers accuracy, which suggests that the compiled size is close to necessary. Neither is a lower bound: a fall in accuracy when the size is reduced does not show that no smaller transformer computes the task, and the paper does not claim one. Sort is the exception in the second experiment: removing a layer leaves the average at 99.0% against 99.8% at the compiled size, and the control with one layer fewer and twice as many heads reaches 99.9%. The paper says the trained single-layer model appears to take advantage of the bounded alphabet to implement bucket sort, which one full-attention head can do (Section 5).

The setting is narrow in three ways. The tasks are synthetic sequence-to-sequence problems over a finite alphabet, and the models are trained on sequences of length 0 to 100. The language models the encoder: its selectors are not masked, so a position may draw on any other position. And the bound is on the number of layers and heads; the paper fixes the embedding dimension at 256 and the feed-forward dimension at 512, except that it doubles the embedding dimension for the one-layer-fewer, twice-as-many-heads control in the second experiment.

What the page does not show is a theorem that training finds a program, a lower bound on the number of layers or heads for any task, or a characterization of which tasks have a short program. The paper's account of learnability, for the decoder, is the restricted language [[RASP-L program|RASP-L]] and the [[RASP generalization conjecture]], which is a conjecture.

## Relation to other ideas

- **The transformer.** [[Transformers]] defines the attention layer, the position-wise network and the encoder and decoder stacks that RASP is a model of. RASP adds no architecture of its own: it is a language for the computation that a stack of those layers performs.
- **Expressivity of transformers.** [[Expressivity of transformers]] collects what is proved about which sequence-to-sequence maps a transformer can represent, including universality results and limits from precision and circuit complexity. RASP is a different kind of claim: a program is a certificate that a particular task is representable at a particular number of layers and heads, and the paper uses it to argue about restricted attention and about the ordering of sublayers (Section 4).
- **RASP-L and length generalization.** [[RASP-L program|RASP-L]] is the restricted version of RASP that [[zhou2023what]] introduce, with bounded integers, restricted index arithmetic and causal attention, because it is intended to be easy to learn. Their [[RASP generalization conjecture]] says that a decoder-only transformer trained to completion on an algorithmic task is likely to [[Length generalization (definition)|length-generalize]] when the true next-token function is representable by one causal transformer at every length, that representation can be written as a short RASP-L program, and the training data is diverse enough that no shorter RASP-L program agrees with the task on the training distribution and disagrees outside it. RASP itself is a language of what is representable, and the conjecture is about what training finds.
- **Recurrent networks.** The paper's motivation is the analogy with automata: finite-state automata give a computational model for recurrent networks, and RASP is proposed to give one for transformers. [[Computational power of recurrent networks]] is the wiki's page on the first half of that analogy.
- **Chain of thought.** A RASP program has no input-dependent loop, so its sequential depth is fixed by its text. [[Chain-of-thought expressivity]] is about what emitting intermediate tokens adds to a fixed-depth model.
