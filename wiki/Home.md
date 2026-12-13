---
type: home
summary: "An open, structured reference on the theory of deep learning: why neural networks train, generalize and learn features."
---

Deep learning works better than classical theory says it should. Networks with far more parameters than data points are trained by local search on a non-convex loss, fit their training data exactly, and still generalize. This wiki collects what is known about why: the theorems, the solvable models, the experiments and the open questions, with every statement marked as proven, derived heuristically, observed, or contested.

It is written for readers who already know how neural networks are built and trained, and it is meant to be read both by people and by language models.

## Six questions

The wiki is organized around six questions.

- [[Expressivity]] — what can a network represent, and at what cost?
- [[Optimization]] — why does training reach low loss on a non-convex objective?
- [[Training dynamics]] — what path does training take, and what does that path select?
- [[Generalization]] — why does a model that can fit anything generalize?
- [[Feature learning]] — what representations do networks build, and how?
- [[Scale and emergence]] — how does behaviour change with size, data and compute?

## Other ways in

Some pages serve several questions at once: a phenomenon that more than one theory tries to explain, a mathematical toolkit, a model in which results are derived. These are catalogued by what they are.

- [[Phenomena]] — the empirical regularities a theory has to explain, such as [[double descent]].
- [[Frameworks]] — the mathematical toolkits: kernels, mean-field limits, statistical physics, random matrices and others.
- [[Model systems]] — the solvable settings in which results are actually derived, such as the [[random features model]].
- [[Architectures]] — theory specific to convolutional networks, transformers, graph networks and generative models.
- [[Foundations]] — the background mathematics, in this wiki's [[Notation|notation]].
- [[Open problems]] — what is not known.
- [[Learning paths]] — routes through the wiki in an order to read them, each toward one question.

## How to read a page

Articles follow one ladder, so that you can stop at the depth you need: the claim in one sentence, a figure you can manipulate, the smallest model that shows the effect, the formal statement with its assumptions, the evidence and its limits, and the papers.

Coloured boxes hold the formal statements, and each says how it is known: a **theorem** is proved under the stated assumptions, a **heuristic result** comes from a calculation that is not rigorous, an **empirical finding** is an observation, and a **conjecture** is labelled as one. Every box is a note of its own. Its page gives the source, the assumptions, what it builds on and what builds on it.

Two badges sit under every title. The first says how well the field understands the subject. The second says how far the page itself has been checked: a *draft* has not yet been compared with its sources and should be read with that in mind.

## Contributing

The wiki is a folder of Markdown files, an Obsidian vault, in a public repository. People and language models contribute through pull requests, and a linter checks every change. Original research is welcome alongside published work, and is always marked as such. Links shown in red lead to pages that are planned but not written; each one is an invitation. See [[Contributing]].
