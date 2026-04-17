# motobag_procgen

Projet de Rust sur la generation procedurale.

Au debut, l'idee etait de faire surtout varier le sac du motard selon la vitesse.
Finalement, j'ai change de direction parce que ce n'etait pas assez visible, et j'ai prefere faire varier le decor.

Le projet affiche une scene simple avec :
- une moto
- un personnage
- un sac
- un tableau de bord
- un decor qui change selon la vitesse

## Fonctionnement actuel

- vitesse controlable avec le clavier
- sol qui defile
- roues qui tournent
- tableau de bord dans la scene
- decor genere proceduralement selon la vitesse
- plusieurs univers : arbustes / rochers, foret, desert avec cactus, buildings
- effet d'alerte rouge a la vitesse maximale

## Controles

- Fleche haut : accelerer
- Fleche bas : ralentir
- ECHAP : quitter

## Lancement

```bash
cargo run