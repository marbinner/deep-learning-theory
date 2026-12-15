---
type: paper
title: "Neural Execution of Graph Algorithms"
authors: ["Petar Veličković", "Rex Ying", "Matilde Padovano", "Raia Hadsell", "Charles Blundell"]
year: 2020
venue: "International Conference on Learning Representations (ICLR 2020)"
arxiv: "1910.10593"
summary: Trains message-passing networks to imitate the steps of classical graph algorithms under supervision on intermediate algorithm states, and finds a max-aggregating network generalises best to graphs 75 times larger than the training ones.
review: draft
---

## What it shows

- Introduces neural graph algorithm execution: a network trained to imitate individual steps and all intermediate outputs of classical graph algorithms — breadth-first search and Bellman-Ford in parallel, Prim's algorithm sequentially — under an encode-process-decode architecture whose processor network is shared between algorithms (Sections 1 and 2.2).
- Hypothesises and verifies empirically that a message-passing network with a max aggregator is best suited to executing these algorithms, whose updates make discrete decisions within neighbourhoods: MPNN-max reaches 100% reachability accuracy at 20 and 50 test nodes and 99.92% mean-step (99.80% last-step) accuracy at 100 test nodes against 99.66%, 94.25% and 94.72% for MPNN-sum at 20, 50 and 100 nodes and 27.17% for MPNN-mean at 100 nodes (Table 1), and 90.91% mean-step predecessor accuracy at 100 nodes against 37.97% for MPNN-sum (Table 2).
- Reports positive transfer between algorithms: learning the shortest-path algorithm with the reachability objective in parallel improves its predecessor accuracy (97.13% mean step at 20 nodes) over the same network trained without reachability (82.40%), and over the classical setup that supervises only the final output (78.97%) (Table 2).
- Reports that the max aggregator's advantage persists up to graphs 75 times the training size, with mean-step predecessor accuracy falling from 97.13% at 20 nodes to 74.90% at 1500 nodes (Table 4), and that the model biases itself to the structural regularity of the graph category it is trained on (Table 5).
- Reports on the sequential task that the max aggregator again generalises best, and that training to choose nodes sequentially beats training the same network to predict the final spanning tree directly, whose accuracy falls to 23.61% at 100 nodes against 90.02% for the sequential training (Table 6).
- Gives an information-theoretic argument that learning two algorithms that share subroutines may help: assuming that the conditional mutual information of their outputs given the input is positive, providing one output reduces the information-theoretic uncertainty in the other and makes it potentially more suitable for learning (Appendix B).

## Limits

The results are on synthetic graphs of seven generated categories, trained on 20-node graphs, with the algorithm's intermediate states as supervision; the paper does not study what a network learns without them beyond the no-algo ablation. The comparison is between architectures on these tasks, not a test of a theory of why they align: the hypothesis that the max aggregator suits discrete neighbourhood decisions is verified empirically. The paper does not quantify sample complexity.
