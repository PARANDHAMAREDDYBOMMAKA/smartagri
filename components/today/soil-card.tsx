import { StyleSheet, View } from 'react-native';

import { useSaveGround, useSoil } from '../../lib/guide';
import { color } from '../../lib/theme';
import type { Ground } from '../../lib/types';
import { Card, Chips, ErrorNote, Loading, Text } from '../ui';

const soils = [
  { value: 'black', label: 'Black' },
  { value: 'red', label: 'Red' },
  { value: 'alluvial', label: 'Brown, near a river' },
  { value: 'sandy', label: 'Sandy' },
];

const waters = [
  { value: 'rain', label: 'Rain only' },
  { value: 'borewell', label: 'Borewell' },
  { value: 'canal', label: 'Canal' },
  { value: 'tank', label: 'Tank or pond' },
];

export function SoilCard({ soilType, waterSource }: Ground) {
  const soil = useSoil();
  const save = useSaveGround();
  const ground = save.isPending ? save.variables : { soilType, waterSource };
  return (
    <Card title="Your soil and water">
      <Chips
        label="What colour is your soil?"
        options={soils}
        value={ground.soilType}
        onChange={(value) => save.mutate({ ...ground, soilType: value })}
      />
      <Chips
        label="Where does your water come from?"
        options={waters}
        value={ground.waterSource}
        onChange={(value) => save.mutate({ ...ground, waterSource: value })}
      />
      <ErrorNote error={save.error} />
      {soil.isPending && <Loading label="Looking up the soil at your farm" />}
      {soil.data && (
        <View style={styles.report}>
          <Text variant="strong" style={styles.kind}>
            {soil.data.kind}
          </Text>
          <Text variant="small">
            Clay {Math.round(soil.data.reading.clay)}%, sand {Math.round(soil.data.reading.sand)}%, pH{' '}
            {soil.data.reading.ph.toFixed(1)}
          </Text>
          {soil.data.advice && <Text>{soil.data.advice.summary}</Text>}
          {soil.data.advice?.tips.map((tip) => (
            <View key={tip} style={styles.tip}>
              <View style={styles.dot} />
              <Text style={styles.flex}>{tip}</Text>
            </View>
          ))}
          <Text variant="small">
            Estimated from the SoilGrids map. For exact results, get a free Soil Health Card test.
          </Text>
        </View>
      )}
    </Card>
  );
}

const styles = StyleSheet.create({
  flex: { flex: 1 },
  report: { gap: 8 },
  kind: { textTransform: 'capitalize' },
  tip: { flexDirection: 'row', gap: 10 },
  dot: { width: 6, height: 6, marginTop: 10, borderRadius: 3, backgroundColor: color.leaf },
});
