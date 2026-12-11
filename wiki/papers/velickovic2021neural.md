---
type: paper
title: "Neural Algorithmic Reasoning"
authors: ["Petar Veličković", "Charles Blundell"]
year: 2021
venue: "Patterns 2(7):100273"
arxiv: "2105.02761"
doi: "10.1016/j.patter.2021.100273"
summary: "An opinion paper proposing neural algorithmic reasoning: processor networks that execute the steps of classical algorithms in a latent space, which could remove the bottleneck that stops algorithms from running on natural inputs."
review: draft
---

## What it shows

- Presents neural algorithmic reasoning as the training of neural networks that execute algorithmic computation, and argues that algorithms and deep learning have complementary qualities: an algorithm comes with guarantees of correctness and complexity, while a neural network can adapt to inputs an algorithm's preconditions exclude (Sections "Algorithms and Deep Learning" and "Algorithmic bottlenecks and neural algorithm execution").
- Gives the blueprint of the field: a processor network `P` is trained to imitate the steps of a classical algorithm on abstract inputs, with an encoder and a decoder around it; after the processor is trained, the encoder and decoder are swapped for ones that read natural inputs, with the processor kept fixed (Section "The blueprint of neural algorithmic reasoning", Figure 1).
- Names three properties a processor network should have: its computation is aligned with the computations of the target algorithm, it operates by matrix multiplications and so admits gradients, and it operates in high-dimensional latent spaces, which the paper argues makes it more data-efficient (Section "Algorithmic bottlenecks and neural algorithm execution").
- Cites XLVIN as an exact instance of the blueprint on Value Iteration, reporting improved data efficiency over traditional reinforcement learning approaches (Section "The blueprint of neural algorithmic reasoning").

## Limits

The paper is an opinion paper: it states no theorem and runs no experiment of its own, and its claims about data efficiency and about the transformative potential of the field are arguments, not results. The three properties a processor should have are listed without a proof that alignment is what makes a network more data-efficient. The evidence it cites for its claims is the work of others.
