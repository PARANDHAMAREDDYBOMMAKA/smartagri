import { useRouter } from 'expo-router';
import { Pressable, StyleSheet, View } from 'react-native';

import { dayMonth } from '../../lib/dates';
import { usePrice, useSeason } from '../../lib/guide';
import { color } from '../../lib/theme';
import type { Crop } from '../../lib/types';
import { Button, Card, Icon, Loading, Text } from '../ui';

function stage({ day, days, sownOn }: Crop) {
  if (day < 0) return `Sowing in ${-day} days, on ${dayMonth(sownOn)}`;
  return day > days ? `Day ${day}, ready since day ${days}` : `Day ${day} of about ${days}`;
}

export function PriceLine({ crop }: { crop: string }) {
  const price = usePrice(crop);
  if (price.isPending) return <Loading label="Checking market prices" />;
  if (!price.data?.found) return <Text variant="small">No market price for {crop} today.</Text>;
  const { price: amount, market, date, source } = price.data;
  return (
    <View>
      <Text variant="strong">{amount}</Text>
      <Text variant="small">
        {[market, date].filter(Boolean).join(', ')}. Source: {source}
      </Text>
    </View>
  );
}

function Growing({ crop }: { crop: Crop }) {
  const router = useRouter();
  const now = crop.steps.find((step) => step.state === 'now');
  const next = crop.steps.find((step) => step.state === 'later');
  const share = Math.max(0, Math.min(1, crop.day / crop.days)) * 100;
  return (
    <Card title={`${crop.name} (${crop.teluguName})`}>
      <View style={styles.progress}>
        <Text variant="small">{stage(crop)}</Text>
        <View style={styles.track} aria-hidden>
          <View style={[styles.fill, { width: `${share}%` }]} />
        </View>
      </View>
      {now && (
        <View>
          <Text variant="small">Now, until {dayMonth(now.ends)}</Text>
          <Text variant="strong">{now.title}</Text>
          <Text>{now.how}</Text>
        </View>
      )}
      {next && (
        <Text variant="small">
          Next: {next.title.toLowerCase()}, from {dayMonth(next.starts)}
        </Text>
      )}
      <PriceLine crop={crop.name} />
      <Button label="See every step" kind="secondary" onPress={() => router.push('/crop')} />
    </Card>
  );
}

function Suggestions() {
  const router = useRouter();
  const season = useSeason();
  const crops = season.data?.works.filter((work) => work.starts_crop && work.suits_farm) ?? [];
  const choose = (name?: string) =>
    router.push(name ? { pathname: '/crop', params: { name } } : '/crop');
  return (
    <Card title="What do you want to grow?">
      <Text>Pick a crop and get every step with dates, from ploughing to harvest.</Text>
      {season.isPending && (
        <Loading label="Finding crops for this karthi, your soil and your water. This takes about half a minute the first time" />
      )}
      {crops.map((crop) => (
        <Pressable
          key={crop.crop_telugu}
          role="button"
          onPress={() => choose(crop.crop_english)}
          style={({ pressed }) => [styles.crop, pressed && styles.pressed]}
        >
          <View style={styles.flex}>
            <Text variant="strong" style={styles.name}>
              {crop.crop_english} ({crop.crop_telugu})
            </Text>
            <Text variant="small">{crop.why_english}</Text>
          </View>
          <Icon name="chevron-right" tint={color.muted} />
        </Pressable>
      ))}
      <Button
        label={crops.length > 0 ? 'Choose another crop' : 'Choose a crop'}
        kind={crops.length > 0 ? 'secondary' : 'primary'}
        onPress={() => choose()}
      />
    </Card>
  );
}

export function CropCard({ crop }: { crop: Crop | null }) {
  return crop ? <Growing crop={crop} /> : <Suggestions />;
}

const styles = StyleSheet.create({
  flex: { flex: 1 },
  progress: { gap: 8 },
  track: { height: 6, borderRadius: 3, backgroundColor: color.line, overflow: 'hidden' },
  fill: { height: 6, borderRadius: 3, backgroundColor: color.leaf },
  crop: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 8,
    padding: 12,
    borderRadius: 12,
    backgroundColor: color.paper,
  },
  pressed: { backgroundColor: color.leafWash },
  name: { textTransform: 'capitalize' },
});
