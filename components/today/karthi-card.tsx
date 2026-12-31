import { useState } from 'react';
import { StyleSheet, View } from 'react-native';

import { dayMonth } from '../../lib/dates';
import { useSeason } from '../../lib/guide';
import type { Period } from '../../lib/types';
import { Button, Card, Loading, Text } from '../ui';

const SHOWN_FIRST = 3;

export function KarthiCard({ karthi, next }: { karthi: Period; next: Period }) {
  const [all, setAll] = useState(false);
  const season = useSeason();
  const works = season.data?.works ?? [];
  const name = [karthi.name, season.data?.karthi_in_english].filter(Boolean).join(' ');
  return (
    <Card title={`${name} karthi`}>
      <Text variant="small">
        {dayMonth(karthi.from)} to {dayMonth(karthi.to)}
        {next.name ? `. Next is ${next.name}, from ${dayMonth(next.from)}` : ''}
      </Text>
      {season.isPending && <Loading label="Reading the farm almanac" />}
      {season.isError && <Text>{season.error.message}</Text>}
      {season.data && <Text>{season.data.summary}</Text>}
      {works.slice(0, all ? undefined : SHOWN_FIRST).map((work) => (
        <View key={work.crop_telugu + work.instruction_english}>
          <Text variant="strong" style={styles.name}>
            {work.crop_english} ({work.crop_telugu})
          </Text>
          <Text>{work.instruction_english}</Text>
        </View>
      ))}
      {works.length > SHOWN_FIRST && (
        <Button
          label={all ? 'Show less' : `Show all ${works.length}`}
          kind="link"
          onPress={() => setAll(!all)}
        />
      )}
      {works.length > 0 && (
        <Text variant="small">
          From the farm almanac on Telugu Wikipedia, which credits Acharya N.G. Ranga Agricultural
          University.
        </Text>
      )}
    </Card>
  );
}

const styles = StyleSheet.create({ name: { textTransform: 'capitalize' } });
