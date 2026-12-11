---
type: concept
summary: The wiki's index of the design choices of deep learning, where each entry is a definition from its source with the properties its family fixes, so that two choices can be compared part by part.
home:
  - "[[Datasets and benchmarks]]"
  - "[[Language models]]"
  - "[[Network components]]"
  - "[[Reinforcement learning]]"
  - "[[Training methods]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> The catalogue is this wiki's index of the design choices of deep learning: an activation, an optimizer, a dataset or a released model is a definition taken from its source, with the properties that its family fixes, and what the wiki knows about a choice is the statements that name it.

**Deep learning is built from a small set of repeated choices.** A method section says which nonlinearity, which normalization, which attention, which optimizer, which schedule and which data; a report of a released model adds its size, its number of layers and the number of tokens it was trained on. The same choices recur across papers under the same names, and a result about one of them is a result about that one and not about the others. The **catalogue** is where the wiki keeps them: sixteen families, from activation functions to trained models, each a table of entries with the properties that its family fixes.

An entry is a note — a definition with a `family` — and it is the same note that a result names in `assumes` or `uses`. The entry of [[Adam]] is both the row of Adam in the table of optimizers and the definition that a result about Adam rests on; there is no second note for it. The entries are planned on the hubs, most of them on [[Network components]], [[Training methods]], [[Reinforcement learning]], [[Datasets and benchmarks]] and [[Language models]], and the site shows each family as a table whose columns can be sorted and whose rows can be set side by side. This is where the theory meets the choices: a theorem is stated for a setting, a setting is made of these choices, and the entries that a theorem names are among its conditions.

## Intuition

A family is a question that a design answers, and its entries are the answers that have names. "What is the nonlinearity?" has the rectifier [[ReLU]], the logistic sigmoid [[Logistic sigmoid]] and the Gaussian error linear unit [[GELU]]. "How is a token's position encoded?" has sinusoidal embeddings [[Sinusoidal positional encoding]], rotary embeddings [[Rotary position embedding]], a relative bias [[T5 relative position bias]], learned vectors added inside attention for the distance between positions [[Relative position representations]] and none at all [[NoPE]]. "Which rule turns a gradient into an update?" has [[Gradient descent (definition)|gradient descent]], [[Stochastic gradient descent with momentum|momentum]], Adam and [[AdamW]]. The properties of a family are the dimensions in which the answers differ: whether an activation is smooth, bounded or a polynomial; where a normalization takes its statistics and whether it centres; whether an optimizer adapts its step coordinate by coordinate and keeps a state for each parameter.

Two things follow from writing a choice down this way.

The first is that an entry is a definition and not a paper. [[AdamW]] is not the paper of [[loshchilov2019decoupled|Loshchilov and Hutter]]; it is the update rule, stated in the wiki's notation, with the passage that defines it. A paper may introduce an entry and say several things about it, and each of those is a statement of its own: the entry's page lists the statements that name it.

The second is that a dash in a table is not a no. An entry gives the values that its sources give; what the developer of a closed model did not disclose stays empty, and the table shows a dash. An empty cell says that the wiki has no value from a source, and not that the entry lacks the property.

## The smallest model that shows it

Take the optimizer family, two of its entries, and one respect in which they differ. [[Adam]] divides the step in each coordinate by the square root of a running average of the squared gradient. [[AdamW]] is that step with the weight decay applied to the parameters directly, not through the gradient of the loss; the family has a property for exactly this difference, `decoupled-weight-decay`.

The difference is not a rewriting of one update as another. For an optimizer that rescales the gradient coordinate by coordinate, with a preconditioner that is not a multiple of the identity, no coefficient of a quadratic penalty gives the same iterates as decaying the weights at every step: the gradient of the penalty is rescaled by the same preconditioner as the gradient of the loss, and the decay is not (Section 2 of [[loshchilov2019decoupled]]). This is the content of the next statement.

![[Weight decay and L2 regularization differ for preconditioned optimizers]]

The statement names [[Weight decay (definition)]], [[L2 regularization (definition)]] and [[Preconditioned stochastic gradient descent]], and it names no data, target, architecture, initialization or regime: it holds whatever those are. The catalogue records the difference between the two ways of applying the decay as a property of an optimizer, and the proposition says that the difference is in the iterates and not only in the notation.

## Formal statement

A property can do more than describe an entry: it can be the exact condition of a theorem. The activation family records `polynomial`, and the universal approximation theorem of Leshno, Lin, Pinkus and Schocken, as the survey of [[mukerjee2026approximation]] states it (Theorem 2.5), says that for a continuous activation this property decides whether the one-hidden-layer networks are dense in the continuous functions on the unit cube. The wiki states the two directions as two results.

![[A non-polynomial activation makes a single hidden layer a universal approximator]]

![[A polynomial activation prevents a single hidden layer from being a universal approximator]]

The second is the converse of the first, and together they say that among continuous activations, being non-polynomial is necessary and sufficient. The distinction that the family records as a property is written, for these theorems, as a condition on the architecture: [[Continuous activation]], [[Non-polynomial activation]] and [[Polynomial activation]]. Both results are existence statements that choose the weights freely, and the survey says that it treats approximation rather than questions of optimization or statistical generalization ([[mukerjee2026approximation]], Section 1). The line is the theorem's; the table can only record which entries fall on which side of it.

## Evidence and limits

What the catalogue can say about an entry is of different strengths.

- **A property can be an identity.** Layer normalization is an entry of the normalization family. Its definition standardizes the summed inputs of a layer over its hidden units on each example, and then rescales and shifts each unit with a learned gain and shift. From that definition alone it follows that scaling the whole weight matrix by a positive factor and shifting all incoming weights by the same vector leaves the output unchanged; the source writes "a scaling factor" without a sign, and the positive sign is what the identity needs, since a negative factor makes the standard deviation scale by its absolute value and the normalized inputs change sign. This is the invariance of Ba, Kiros and Hinton in Section 5.1 of [[ba2016layer]].

  ![[Layer normalization is invariant to scaling and shifting the weight matrix]]

  The statement needs no data, target, initialization, objective, algorithm or regime: it is algebra on one layer. It is a finding about an entry, and the page of the entry shows it beside the properties of the family: where the layer takes its statistics, whether it centres, and whether the gain and the shift are learned.

- **A comparison in this family is an experiment.** The positional-encoding family asks how a sequence model is told where a token stands, and its entries are schemes: absolute embeddings, a relative bias, rotary embeddings, ALiBi, or none at all. The source of the next statement ([[kazemnejad2023impact]]) trains a decoder-only transformer with each of four explicit encodings and with none, on ten tasks, and compares their accuracy at lengths longer than those seen in training; the statement reports what it found.

  ![[Decoder-only transformers without positional encoding extrapolate better than with explicit encodings]]

  Its setting is ten tasks, decoder-only transformers of about 107 million parameters trained from scratch; the eight generated tasks use training lengths up to 20 and test lengths up to 40, while SCAN and PCFG use their original length-generalization splits. The source says that it could not study how large-scale pretraining affects the encodings, and its larger check is on language-model perplexity rather than on these tasks ([[kazemnejad2023impact]]). The finding is a ranking over ten tasks and three seeds, not a claim that one entry wins every task.

- **The catalogue is not a theory of the choices that it records.** The survey that states the two theorems above says in its conclusion that approximation theory is far less developed for transformers, normalization layers and graph networks than for feedforward networks with rectified or sigmoidal activations ([[mukerjee2026approximation]], Section 4). A table puts two entries side by side; whether the difference between them changes what a network can do is a separate statement, which the catalogue does not make.

- **Many entries are planned and not written.** A hub plans an entry with its family in brackets, and until somebody writes the note the table has no row for it. A family with no written entry still has its properties, and the theorems above are stated under one of them.

## Relation to other ideas

The catalogue sits between the articles on components and the statements that hold for them. [[Activation functions]] collects the conditions that the density theorems ask of an activation, and [[Universal approximation theorem]] is the article on those theorems. [[Normalization layers]] is the article on batch and layer normalization and on what is known of their effect on training, and [[Weight decay]] is the article on the regularizer that AdamW applies. The hubs plan the entries of the families that they cover.

An entry that a statement can hold under is a condition as well as a row of a table: it is a definition with an `axis`, so a result that names it in `assumes` holds under it, and the tables of what is known put that result in the row of the setting it names. [[Note types and properties]] says how an entry is written, what each property of a family holds, and which families exist. What the catalogue does not do is rank its entries or collect the experiments that compare them: a comparison is a statement of its own, with its own setting, like the experiment above.
