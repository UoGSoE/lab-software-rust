import { Button, Callout, Card, Heading, Text } from '@fluxui-dev/react';
import { Form, Head } from '@inertiajs/react';

type LastYearsCourse = { code: string; software: string[] };

type Props = {
    name: string;
    courses: LastYearsCourse[];
    done: boolean;
    requestsOpen: boolean;
};

export default function SignOffLastYear({ name, courses, done, requestsOpen }: Props) {
    return (
        <>
            <Head title="Use last year's software again" />

            <div className="flex min-h-screen items-center justify-center p-6">
                <Card className="w-full max-w-lg space-y-6">
                    <Heading size="xl" level={1}>
                        {done ? "You're all set" : `Hello ${name}`}
                    </Heading>

                    {courses.length === 0 ? (
                        <Text>You didn't sign off any courses last year.</Text>
                    ) : (
                        <>
                            <Text>
                                {done
                                    ? 'Your software requests from last year will be used again this year:'
                                    : 'Last year you signed off these courses:'}
                            </Text>

                            <div className="space-y-3">
                                {courses.map((course) => (
                                    <div key={course.code}>
                                        <Text variant="strong">{course.code}</Text>
                                        {course.software.length === 0 ? (
                                            <Text>No special software</Text>
                                        ) : (
                                            <ul className="list-disc pl-6">
                                                {course.software.map((software) => (
                                                    <li key={software}>
                                                        <Text>{software}</Text>
                                                    </li>
                                                ))}
                                            </ul>
                                        )}
                                    </div>
                                ))}
                            </div>
                        </>
                    )}

                    {!done && courses.length > 0 && requestsOpen && (
                        <Form action={window.location.pathname + window.location.search} method="post">
                            {({ processing }) => (
                                <Button type="submit" variant="primary" loading={processing} className="w-full">
                                    Use the same software this year
                                </Button>
                            )}
                        </Form>
                    )}

                    {!done && !requestsOpen && (
                        <Callout variant="warning" heading="Software requests are closed at the moment." />
                    )}

                    <Button href="/" className="w-full">
                        {done ? 'Go to the course list' : 'Log in to make changes instead'}
                    </Button>
                </Card>
            </div>
        </>
    );
}
