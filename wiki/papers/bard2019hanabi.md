---
type: paper
title: "The Hanabi Challenge: A New Frontier for AI Research"
authors: ["Nolan Bard", "Jakob N. Foerster", "Sarath Chandar", "Neil Burch", "Marc Lanctot", "H. Francis Song", "Emilio Parisotto", "Vincent Dumoulin", "Subhodeep Moitra", "Edward Hughes", "Iain Dunning", "Shibl Mourad", "Hugo Larochelle", "Marc G. Bellemare", "Michael Bowling"]
year: 2020
venue: "Artificial Intelligence, Vol. 280, 103216"
arxiv: "1902.00506"
doi: 10.1016/j.artint.2019.103216
summary: "Introduces the Hanabi Learning Environment and proposes Hanabi, a cooperative card game for two to five players with imperfect information, as a benchmark for multi-agent reinforcement learning and theory-of-mind reasoning."
review: draft
---

## What it shows

- **The environment.** The paper releases the Hanabi Learning Environment, an open-source reinforcement learning environment for Hanabi, written in Python and C++ with an interface similar to OpenAI Gym. It includes an environment state class that generates observations and rewards and advances one step per integer action, and its default observation is a bitstring that includes the card knowledge from previous hints, with a minimal observation available to researchers interested in memory (Section 3.1).
- **The game.** Hanabi is a cooperative game for two to five players with imperfect information: each player sees every hand but their own. A deck of 50 cards has ten cards of each of five colours, three 1s, two 2s, two 3s, two 4s and one 5 of each colour. On a turn the active player gives a hint, plays a card or discards a card; a hint costs one of eight information tokens, a discard is allowed when fewer than eight remain and recovers one, and an unsuccessful play costs one of three lives. The game ends when all five stacks are complete, when three lives are lost, or when the deck is exhausted and every player has taken a final turn; a game that ends before three lives are lost scores one point per card in the stacks, up to 25, and a game that ends after three lives are lost scores zero (Section 2).
- **Two challenges.** The paper proposes self-play learning of a joint policy and ad-hoc team play with unknown partners (Section 3). It defines a sample-limited regime of at most 100 million environment steps and an unlimited regime, and recommends reporting training curves, score histograms, and the mean and standard deviation over at least 1000 games (Section 3.2).
- **Results.** The learning agents are compared with rule-based bots. Neither Rainbow nor ACHA reaches the best hand-coded agent in the two-player setting, and neither reaches any hand-coded agent with more than two players (Section 4.3, Table 1). In ad-hoc teams performance drops sharply, with some agents scoring essentially zero (Section 4.4).
- **Limits.** The paper is a challenge paper: it evaluates current learning agents against hand-coded bots and reports that they fall short rather than solving the game (Section 4.3). BAD was tested only on two-player Hanabi and a small synthetic game, so the paper does not claim it is a general algorithmic improvement (Section 4.3). The paper does not characterize the environment's reward as dense or sparse.
