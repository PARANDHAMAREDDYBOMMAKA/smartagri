import { useLocalSearchParams, useRouter } from 'expo-router';
import { useState } from 'react';
import { StyleSheet, View } from 'react-native';

import { SowingDate } from '../components/sowing-date';
import { PriceLine } from '../components/today/crop-card';
import { Button, ErrorNote, Field, Icon, Loading, Page, Text } from '../components/ui';
import { addDays, dayMonth, today } from '../lib/dates';
import { useMoveSowing, useStartCrop, useStopCrop, useToday } from '../lib/guide';
import { color } from '../lib/theme';
import type { Crop, Step } from '../lib/types';

const DAYS_TO_GET_READY = 21;

function StepRow({ step, last }: { step: Step; last: boolean }) {
  const now = step.state === 'now';
  const done = step.state === 'done';
  return (
    <View style={styles.step}>
      <View style={styles.rail}>
        <View style={[styles.mark, now && styles.markNow, done && styles.markDone]}>
          {done && <Icon name="check" size={14} tint={color.surface} />}
        </View>
        {!last && <View style={styles.line} />}
      </View>
      <View style={styles.stepText}>
        <Text variant="small">
          {now ? 'Now, ' : ''}
          {dayMonth(step.starts)} to {dayMonth(step.ends)}
        </Text>
        <Text variant="strong">{step.title}</Text>
        {!done && <Text>{step.how}</Text>}
      </View>
    </View>
  );
}

function Growing({ crop, onBack }: { crop: Crop; onBack: () => void }) {
  const [sownOn, setSownOn] = useState(crop.sownOn);
  const move = useMoveSowing();
  const stop = useStopCrop();
  return (
    <Page onBack={onBack}>
      <Text variant="title">
        {crop.name} ({crop.teluguName})
      </Text>
      <PriceLine crop={crop.name} />
      <View>
        {crop.steps.map((step, i) => (
          <StepRow key={step.title + step.starts} step={step} last={i === crop.steps.length - 1} />
        ))}
      </View>
      <Text variant="small">
        Prepared by AI from university crop pages, your soil and your district. Check with your local
        agriculture officer before big decisions.
      </Text>
      <Text variant="heading">Sowing date</Text>
      <SowingDate value={sownOn} onChange={setSownOn} />
      {sownOn !== crop.sownOn && (
        <Button label="Save new date" onPress={() => move.mutate(sownOn)} busy={move.isPending} />
      )}
      <ErrorNote error={move.error ?? stop.error} />
      <Button
        label="Remove this crop"
        kind="danger"
        onPress={() => stop.mutate(undefined, { onSuccess: onBack })}
        busy={stop.isPending}
      />
    </Page>
  );
}

function StartCrop({ suggested, onBack }: { suggested?: string; onBack: () => void }) {
  const [name, setName] = useState(suggested ?? '');
  const [sownOn, setSownOn] = useState(() => addDays(today(), DAYS_TO_GET_READY));
  const start = useStartCrop();
  return (
    <Page onBack={onBack}>
      <Text variant="title">Start a crop</Text>
      <Field
        label="Crop"
        placeholder="Groundnut, వేరుశనగ, tomato"
        value={name}
        onChangeText={setName}
        autoCorrect={false}
      />
      {suggested && name === suggested && <PriceLine crop={suggested} />}
      <Text variant="heading">When will you sow, or when did you?</Text>
      <SowingDate value={sownOn} onChange={setSownOn} />
      <Text variant="small">
        If you have not ploughed yet, leave about three weeks to get the field ready.
      </Text>
      <ErrorNote error={start.error} />
      <Button
        label="Make my plan"
        onPress={() => start.mutate({ name: name.trim(), sownOn })}
        busy={start.isPending}
      />
      {start.isPending && (
        <Loading label="Reading university guides and writing your plan. This can take up to a minute" />
      )}
    </Page>
  );
}

export default function CropScreen() {
  const router = useRouter();
  const { name } = useLocalSearchParams<{ name?: string }>();
  const crop = useToday(true).data?.crop;
  const back = () => (router.canGoBack() ? router.back() : router.replace('/'));
  return crop ? (
    <Growing key={crop.sownOn} crop={crop} onBack={back} />
  ) : (
    <StartCrop suggested={name} onBack={back} />
  );
}

const styles = StyleSheet.create({
  step: { flexDirection: 'row', gap: 14 },
  rail: { alignItems: 'center', width: 24 },
  mark: {
    width: 24,
    height: 24,
    borderRadius: 12,
    borderWidth: 2,
    borderColor: color.line,
    alignItems: 'center',
    justifyContent: 'center',
    backgroundColor: color.surface,
  },
  markNow: { borderColor: color.leaf, borderWidth: 7 },
  markDone: { borderColor: color.leaf, backgroundColor: color.leaf },
  line: { flex: 1, width: 2, backgroundColor: color.line },
  stepText: { flex: 1, paddingBottom: 20, gap: 2 },
});
