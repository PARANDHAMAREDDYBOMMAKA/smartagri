import { Redirect, useIsFocused, useRouter } from 'expo-router';
import { StatusBar } from 'expo-status-bar';
import { ActivityIndicator, Pressable, RefreshControl, ScrollView, StyleSheet, View } from 'react-native';
import Animated, { FadeIn } from 'react-native-reanimated';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

import { FarmPlan } from '../components/farm-plan';
import { FieldScene } from '../components/field-scene';
import { CropCard } from '../components/today/crop-card';
import { KarthiCard } from '../components/today/karthi-card';
import { SoilCard } from '../components/today/soil-card';
import { TasksCard, Warnings } from '../components/today/tasks-card';
import { Button, column, ErrorNote, Icon, Text } from '../components/ui';
import { useToday } from '../lib/guide';
import { useMe } from '../lib/session';
import { color, space } from '../lib/theme';

function AskBar() {
  const router = useRouter();
  const { bottom } = useSafeAreaInsets();
  return (
    <View style={[styles.askArea, { paddingBottom: bottom + 10 }]}>
      <Pressable
        role="button"
        onPress={() => router.push('/assistant')}
        style={({ pressed }) => [column, styles.ask, pressed && styles.askPressed]}
      >
        <Icon name="message-question-outline" tint={color.leaf} />
        <Text style={styles.askText}>Ask about crops, prices or weather</Text>
      </Pressable>
    </View>
  );
}

export default function TodayScreen() {
  const focused = useIsFocused();
  const me = useMe().data;
  const today = useToday(!!me?.farm);
  if (!me) return null;
  if (!me.farm) return <Redirect href="/farm" />;
  if (!today.data) {
    return (
      <View style={styles.waiting}>
        {today.isError ? (
          <>
            <ErrorNote error={today.error} />
            <Button label="Try again" onPress={() => today.refetch()} busy={today.isFetching} />
          </>
        ) : (
          <>
            <ActivityIndicator size="large" color={color.leaf} />
            <Text>Getting your farm ready</Text>
          </>
        )}
      </View>
    );
  }
  const { place, weather, warnings, crop, karthi, nextKarthi, soilType, waterSource } = today.data;
  return (
    <View style={styles.screen}>
      {focused && <StatusBar style="light" />}
      <ScrollView
        contentInsetAdjustmentBehavior="never"
        refreshControl={
          <RefreshControl
            refreshing={today.isRefetching}
            onRefresh={() => {
              today.refetch();
            }}
          />
        }
      >
        <Animated.View entering={FadeIn.duration(300)}>
          <FieldScene name={me.name} place={place} now={weather.now} />
          <View style={[column, styles.cards]}>
            <Warnings alerts={warnings} />
            {crop && <TasksCard />}
            <CropCard crop={crop} />
            <KarthiCard karthi={karthi} next={nextKarthi} />
            <FarmPlan days={weather.days} />
            <SoilCard soilType={soilType} waterSource={waterSource} />
            <Text variant="small">Weather data by Open-Meteo.com.</Text>
          </View>
        </Animated.View>
      </ScrollView>
      <AskBar />
    </View>
  );
}

const styles = StyleSheet.create({
  screen: { flex: 1, backgroundColor: color.paper },
  cards: { paddingHorizontal: space.m, paddingTop: space.m, paddingBottom: space.l, gap: space.m },
  askArea: {
    paddingHorizontal: space.m,
    paddingTop: 10,
    borderTopWidth: StyleSheet.hairlineWidth,
    borderTopColor: color.line,
    backgroundColor: color.surface,
  },
  ask: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: 10,
    minHeight: 52,
    paddingHorizontal: 18,
    borderRadius: 26,
    backgroundColor: color.leafWash,
  },
  askPressed: { opacity: 0.8 },
  askText: { color: color.leaf },
  waiting: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    gap: space.l,
    padding: space.l,
    backgroundColor: color.paper,
  },
});
