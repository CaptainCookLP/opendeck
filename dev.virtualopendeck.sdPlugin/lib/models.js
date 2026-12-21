'use strict';
// Gerätedefinitionen. Positionen folgen den echten OpenDeck-Plugins:
//  - Tasten zeilenweise von links oben (0 .. rows*cols-1)
//  - Encoder 0 .. encoders-1
// `encoderDisplays`: Display über jedem Drehregler (OpenDeck sendet dafür setImage mit controller "Encoder").
// `lcdKeys`: Anzahl der Tasten MIT Display (die restlichen sind reine Hardware-Tasten).
const AKP03 = { rows: 3, cols: 3, encoders: 3, lcdKeys: 6, keyPx: 60, encoderDisplays: false, type: 0 };
// AKP05: 2x5 LCD-Tasten, darunter ein Touch-Streifen mit einem Display je Drehregler (OpenDeck-Typ 7 = StreamDeck Plus).
const AKP05 = { rows: 2, cols: 5, encoders: 4, lcdKeys: 10, keyPx: 72, encoderDisplays: true, type: 7 };
const AKP153 = { rows: 3, cols: 6, encoders: 0, lcdKeys: 18, keyPx: 85, encoderDisplays: false, type: 0 };

const MODELS = {
  akp03: { name: 'Ajazz AKP03', family: 'akp03', ...AKP03 },
  akp03e: { name: 'Ajazz AKP03E', family: 'akp03', ...AKP03 },
  akp03r: { name: 'Ajazz AKP03R', family: 'akp03', ...AKP03 },
  akp05: { name: 'Ajazz AKP05', family: 'akp05', ...AKP05 },
  akp05e: { name: 'Ajazz AKP05E', family: 'akp05', ...AKP05 },
  akp05epro: { name: 'Ajazz AKP05E Pro', family: 'akp05', ...AKP05 },
  akp153: { name: 'Ajazz AKP153', family: 'akp153', ...AKP153 },
  akp153e: { name: 'Ajazz AKP153E', family: 'akp153', ...AKP153 },
  akp153r: { name: 'Ajazz AKP153R', family: 'akp153', ...AKP153 },
};

module.exports = { MODELS };
