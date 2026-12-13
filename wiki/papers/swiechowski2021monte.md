---
type: paper
title: "Monte Carlo Tree Search: A Review of Recent Modifications and Applications"
authors: [Maciej Świechowski, Konrad Godlewski, Bartosz Sawicki, Jacek Mańdziuk]
year: 2022
venue: "Artificial Intelligence Review, vol. 56, no. 3, pp. 2497-2562, published online 19 July 2022 (print issue 2023)"
arxiv: "2103.04931"
doi: 10.1007/s10462-022-10228-y
summary: "A survey of Monte Carlo tree search since 2012: modifications of the classic algorithm for games and beyond, its combination with machine learning and evolutionary methods, and its parallelization."
review: draft
---

## What it shows

- Section 2 sets out the classic MCTS algorithm: its four phases per iteration (selection, expansion, simulation, backpropagation) over a Markov decision process, the UCT selection rule of Kocsis and Szepesvári (2006) and its exploration constant, and the enhancements proposed before 2012 (RAVE, transposition tables, the history heuristic).
- Section 5 records how MCTS is combined with machine learning, the AlphaGo approach in which a policy network supplies prior probabilities of the moves and a value network evaluates the leaves of the search, and how MCTS serves as a trainer or demonstrator for reinforcement learners.
- The survey covers contributions published since 2012, when the previous major survey by Browne et al. (2012) appeared; it states that the majority of the works it analyses optimize parameters such as the exploration constant empirically, and it reports no theory of its own.

## Limits

- The paper reports no theory of its own, and it is a catalogue of modifications and applications of other papers' methods, not a source of results about any single algorithm.
- The original papers that introduced MCTS are not on arXiv: the survey names Kocsis and Szepesvári (2006) in its Introduction, in Section 2.2 and in its references, and Coulom (2006) in its Introduction and in its references, but reproduces neither text.
